//! Lookups of generated hashes against a server that expects each batch.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use bolero_generator::{TypeGenerator, produce};
use httpmock::{Method, Mock};
use serde_json::{Value, json};
use turboshard_plan::TaskHash;

use super::connected_cache::{ConnectedCache, SERVER};
use super::hash_probe::{HashProbe, HeldHashes};
use crate::cache::CacheLookup;
use crate::tests::support::TestFailure;

/// How many cases have opened.
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// A lookup of generated hashes against a server expecting each batch.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct LookupCases {
    /// The hashes asked, in order, with repeats.
    #[generator(produce::<Vec<_>>().with().len(0usize..=450))]
    probes: Vec<HashProbe>,
}

impl LookupCases {
    /// The hash turbo sends.
    fn hash_text(hash: u32) -> TaskHash {
        TaskHash::from(format!("{hash:016x}"))
    }

    /// What the cache holds for each distinct hash.
    fn held_hashes(&self) -> HeldHashes {
        self.probes
            .iter()
            .fold(HeldHashes::new(), |mut held, probe| {
                let hit = probe.hit.then_some(probe.millis);
                held.entry(Self::hash_text(probe.hash)).or_insert(hit);
                held
            })
    }

    /// The answer the cache gives one batch, as turbo's tests record it.
    fn batch_body(held: &HeldHashes, batch: &[String]) -> Value {
        let answer = |hash: &String| {
            let ms =
                held.get(&TaskHash::from(hash.as_str())).copied().flatten();
            let hit = ms.map(|ms| {
                json!({"size": 12, "taskDurationMs": ms,
                    "sha": "abc", "dirtyHash": "def"})
            });
            (hash.clone(), hit.unwrap_or(Value::Null))
        };
        Value::Object(batch.iter().map(answer).collect())
    }

    /// Serves each batch of 100 under `prefix`, expecting it once.
    async fn serve_batches(
        prefix: &str,
        held: &HeldHashes,
    ) -> Vec<Mock<'static>> {
        let hashes: Vec<String> =
            held.keys().map(ToString::to_string).collect();
        let mut mocks = Vec::new();
        for batch in hashes.chunks(100) {
            let (path, body) = (
                format!("{prefix}/v8/artifacts"),
                Self::batch_body(held, batch),
            );
            let mock = SERVER
                .mock_async(|when, then| {
                    when.method(Method::POST)
                        .path(path)
                        .json_body(json!({ "hashes": batch }));
                    then.status(200).json_body(body);
                })
                .await;
            mocks.push(mock);
        }
        mocks
    }

    /// What the answers should be.
    fn expected_answers(held: &HeldHashes) -> BTreeMap<TaskHash, CacheLookup> {
        let lookup = |ms: &Option<u32>| {
            ms.map_or(CacheLookup::Miss, |ms| {
                CacheLookup::Hit(Duration::from_millis(u64::from(ms)))
            })
        };
        held.iter()
            .map(|(hash, ms)| (hash.clone(), lookup(ms)))
            .collect()
    }

    /// The same lookups with every hash missing.
    pub(super) fn with_missing_hashes(&self) -> Self {
        let miss = |probe: &HashProbe| HashProbe {
            hit: false,
            ..probe.clone()
        };
        Self {
            probes: self.probes.iter().map(miss).collect(),
        }
    }

    /// Asks for every probe; each batch goes once, every hash answered once.
    pub(super) async fn check_lookup_batches(&self) -> Result<(), TestFailure> {
        let case = OPENED.fetch_add(1, Ordering::Relaxed);
        let prefix = format!("/lookup-{case}");
        let held = self.held_hashes();
        let mocks = Self::serve_batches(&prefix, &held).await;
        let connected = ConnectedCache::connect_to(&prefix)?;
        let asked: Vec<TaskHash> = self
            .probes
            .iter()
            .map(|p| Self::hash_text(p.hash))
            .collect();
        let answers = connected.cache.lookup_hashes(&asked).await;
        for mock in &mocks {
            mock.assert_calls_async(1).await;
        }
        assert_eq!(answers.0, Self::expected_answers(&held));
        let all_missed = held.values().all(Option::is_none);
        assert_eq!(answers.has_only_misses(), !held.is_empty() && all_missed);
        Ok(())
    }
}

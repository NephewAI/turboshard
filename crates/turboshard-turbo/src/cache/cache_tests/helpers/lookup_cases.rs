//! Generated hash lookups against a mock server that expects each batch exactly
//! once.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use bolero_generator::{TypeGenerator, produce};
use httpmock::{Method, Mock};
use serde_json::{Value, json};
use tracing::instrument::WithSubscriber as _;
use turboshard_plan::TaskHash;

use super::connected_cache::{ConnectedCache, SERVER, WaitLimit};
use super::hash_probe::{HashProbe, HeldHashes};
use super::warning_counter::WarningCounter;
use crate::cache::CacheLookup;
use crate::lib_tests::helpers::workspace_runs::TestFailure;

/// The number of cases that have opened, which makes each case's path prefix
/// unique.
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// A lookup of generated hashes against a mock server that expects each batch.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct LookupCases {
    /// The hashes that are asked for, in order and with repeats.
    #[generator(produce::<Vec<_>>().with().len(0usize..=450))]
    probes: Vec<HashProbe>,
    /// How long turbo waits on the server.
    limit: WaitLimit,
}

impl LookupCases {
    /// Returns the hash text that turbo sends for a probe's number.
    fn hash_text(hash: u32) -> TaskHash {
        TaskHash::from(format!("{hash:016x}"))
    }

    /// Returns what the cache holds for each distinct hash.
    fn held_hashes(&self) -> HeldHashes {
        self.probes
            .iter()
            .fold(HeldHashes::new(), |mut held, probe| {
                let hit = probe.hit.then_some(probe.millis);
                held.entry(Self::hash_text(probe.hash)).or_insert(hit);
                held
            })
    }

    /// Returns the answer that the cache gives one batch, in the shape that
    /// turbo's own tests record.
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

    /// Serves each batch of 100 hashes under `prefix` and expects each one
    /// exactly once.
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

    /// Returns the answers that the lookup should produce.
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

    /// Returns the same lookups with every hash missing from the cache.
    pub(crate) fn with_missing_hashes(&self) -> Self {
        let miss = |probe: &HashProbe| HashProbe {
            hit: false,
            ..probe.clone()
        };
        Self {
            probes: self.probes.iter().map(miss).collect(),
            ..self.clone()
        }
    }

    /// Asks for every probe, and checks that each batch is sent once and every
    /// hash is answered once.
    pub(crate) async fn check_lookup_batches(&self) -> Result<(), TestFailure> {
        let case = OPENED.fetch_add(1, Ordering::Relaxed);
        let prefix = format!("/lookup-{case}");
        let held = self.held_hashes();
        let mocks = Self::serve_batches(&prefix, &held).await;
        let connected = ConnectedCache::connect_to(&prefix, self.limit)?;
        let asked: Vec<TaskHash> = self
            .probes
            .iter()
            .map(|p| Self::hash_text(p.hash))
            .collect();
        let counter = WarningCounter::default();
        let answers = connected
            .cache
            .lookup_hashes(&asked)
            .with_subscriber(counter.clone())
            .await;
        for mock in &mocks {
            mock.assert_calls_async(1).await;
        }
        assert_eq!(answers, Self::expected_answers(&held));
        let nothing_hit = held.values().all(Option::is_none);
        let warned = usize::from(!asked.is_empty() && nothing_hit);
        assert_eq!(counter.0.load(Ordering::Relaxed), warned);
        Ok(())
    }
}

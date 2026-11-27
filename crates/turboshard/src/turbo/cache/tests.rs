//! Properties of cache lookups and of the stored plan and failed lists.

use std::collections::BTreeMap;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use bolero::check;
use bolero_generator::{TypeGenerator, produce};
use httpmock::{Method, Mock, MockServer};
use serde_json::{Value, json};
use turboshard_plan::{Milliseconds, ShardName, TaskHash};

use super::*;
use crate::environment::{VarName, VarValue};
use crate::turbo::support::{Block, Budget, Failure, Git, Written};

/// Lookup cases run.
static LOOKUPS: Budget = Budget::of(25);
/// Store cases run.
static STORES: Budget = Budget::of(15);

/// The server every case shares, each under its own path prefix.
static SERVER: LazyLock<MockServer> = LazyLock::new(MockServer::start);

/// How many cases have opened.
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// One hash the cache is asked for, and whether it holds it.
#[derive(Debug, Clone, TypeGenerator)]
struct Probe {
    /// The hash as a number, written as 16 hex characters.
    #[generator(0..400u32)]
    hash: u32,
    /// Whether the cache holds it.
    hit: bool,
    /// The duration it records.
    #[generator(1..5_000u32)]
    millis: u32,
}

/// What the cache holds for each distinct hash, the first probe winning.
type Held = BTreeMap<TaskHash, Option<u32>>;

/// A cache connected to a case's prefix of the shared server.
struct Connected {
    /// The cache.
    cache: RemoteCache,
    /// Its staging directory, which lives as long as the cache.
    _dir: tempfile::TempDir,
}

/// A lookup of generated hashes against a server that answers each batch it expects.
#[derive(Debug, Clone, TypeGenerator)]
struct Lookups {
    /// The hashes asked, in order, with repeats.
    #[generator(produce::<Vec<_>>().with().len(0usize..=450))]
    probes: Vec<Probe>,
}

impl Connected {
    /// Connects to `prefix` on the shared server as a linked team.
    fn to(prefix: &str) -> Result<Self, Failure> {
        let dir = tempfile::tempdir()?;
        let vars = [
            ("TURBO_API", format!("{}{prefix}", SERVER.base_url())),
            ("TURBO_TEAMID", "team_cache_case".to_owned()),
            ("TURBO_TOKEN", "run-token".to_owned()),
        ];
        let settings = TurboSettings::from_pairs(
            vars.into_iter()
                .map(|(n, v)| (VarName::from(n), VarValue::from(v))),
        );
        let staging = Staging(dir.path().to_path_buf());
        let cache = RemoteCache::connect(&settings, staging)?;
        Ok(Self { cache, _dir: dir })
    }
}

impl Lookups {
    /// The hash turbo sends.
    fn text(hash: u32) -> TaskHash {
        TaskHash::from(format!("{hash:016x}"))
    }

    /// What the cache holds for each distinct hash.
    fn held(&self) -> Held {
        let mut held = Held::new();
        for probe in &self.probes {
            let hit = probe.hit.then_some(probe.millis);
            held.entry(Self::text(probe.hash)).or_insert(hit);
        }
        held
    }

    /// The answer the cache gives one batch, as turbo's own tests record it.
    fn body(held: &Held, batch: &[String]) -> Value {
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
    async fn serve(prefix: &str, held: &Held) -> Vec<Mock<'static>> {
        let hashes: Vec<String> =
            held.keys().map(ToString::to_string).collect();
        let mut mocks = Vec::new();
        for batch in hashes.chunks(100) {
            let (path, body) =
                (format!("{prefix}/v8/artifacts"), Self::body(held, batch));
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
    fn expected(held: &Held) -> BTreeMap<TaskHash, Lookup> {
        let lookup = |ms: &Option<u32>| {
            ms.map_or(Lookup::Miss, |ms| {
                Lookup::Hit(Milliseconds(u64::from(ms)))
            })
        };
        held.iter()
            .map(|(hash, ms)| (hash.clone(), lookup(ms)))
            .collect()
    }

    /// Asks for every probe and checks each batch was sent once and every hash answered once.
    async fn check(&self) -> Result<(), Failure> {
        let prefix =
            format!("/lookup-{}", OPENED.fetch_add(1, Ordering::Relaxed));
        let held = self.held();
        let mocks = Self::serve(&prefix, &held).await;
        let connected = Connected::to(&prefix)?;
        let asked: Vec<TaskHash> =
            self.probes.iter().map(|p| Self::text(p.hash)).collect();
        let answers = connected.cache.query(&asked).await;
        for mock in &mocks {
            mock.assert_calls_async(1).await;
        }
        assert_eq!(answers.0, Self::expected(&held));
        Ok(())
    }
}

/// A plan and a failed list to store under a run key and shard.
#[derive(Debug, Clone, TypeGenerator)]
struct Stores {
    /// The run attempt.
    key: RunKey,
    /// The shard.
    shard: ShardName,
    /// The failed list.
    failed: FailedList,
    /// The plan, as any serde value.
    plan: Vec<u16>,
}

impl Stores {
    /// The run key made unique to a case, so cases share no artifacts.
    fn keyed(&self, case: usize) -> RunKey {
        let repository = format!("{}/{case}", self.key.repository);
        RunKey {
            repository: Repository::from(repository),
            ..self.key.clone()
        }
    }

    /// Stores the plan and failed list through a cache, and waits for the uploads.
    async fn store(
        &self,
        key: &RunKey,
        written: &Written,
    ) -> Result<(), Failure> {
        let staging = Staging(written.root());
        let first = RemoteCache::connect(&written.settings(), staging)?;
        assert_eq!(first.put_plan(key, &self.plan).await, Stored::Queued);
        let put = first.put_failed(key, &self.shard, &self.failed).await;
        assert_eq!(put, Stored::Queued);
        Ok(first.finish().await?)
    }

    /// Stores through one cache and reads back through another.
    async fn check(&self) -> Result<(), Failure> {
        let written = Written::mock_only()?;
        let key = self.keyed(written.case);
        self.store(&key, &written).await?;
        let other = Git::scratch()?;
        let staging = Staging(other.path().to_path_buf());
        let second = RemoteCache::connect(&written.settings(), staging)?;
        let plan = second.plan::<Vec<u16>>(&key).await?;
        assert_eq!(plan, Some(self.plan.clone()));
        let failed = second.failed(&key, &self.shard).await?;
        assert_eq!(failed, Some(self.failed.clone()));
        let attempt = RunAttempt(key.attempt.0.wrapping_add(1));
        let missing = RunKey { attempt, ..key };
        assert_eq!(second.plan::<Vec<u16>>(&missing).await?, None);
        Ok(second.finish().await?)
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_query_sends_batches_of_at_most_100_and_answers_every_hash_once() {
    check!().with_type::<Lookups>().for_each(|lookups| {
        if LOOKUPS.spend() {
            let outcome = Block::on(lookups.check());
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    });
}

#[test]
fn artifact_hashes_are_sixteen_hex_characters_and_plan_differs_from_failed() {
    check!()
        .with_type::<(RunKey, ShardName)>()
        .for_each(|(key, shard)| {
            let hashes = [key.plan_hash(), key.failed_hash(shard)];
            let hex = |hash: &ArtifactHash| {
                let text = hash.as_ref();
                text.len() == 16 && text.chars().all(|c| c.is_ascii_hexdigit())
            };
            assert!(hashes.iter().all(hex));
            assert_ne!(hashes[0], hashes[1]);
        });
}

#[test]
fn the_hash_changes_with_the_run_attempt_and_shard_only() {
    check!()
        .with_type::<(RunKey, RunId, ShardName, ShardName)>()
        .for_each(|(key, run, shard, other_shard)| {
            let moved = RunKey {
                run: *run,
                ..key.clone()
            };
            assert_eq!(moved.plan_hash() == key.plan_hash(), run == &key.run);
            let attempt = RunAttempt(key.attempt.0.wrapping_add(1));
            let later = RunKey {
                attempt,
                ..key.clone()
            };
            assert_ne!(later.plan_hash(), key.plan_hash());
            let same = key.failed_hash(other_shard) == key.failed_hash(shard);
            assert_eq!(same, other_shard == shard);
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stored_plan_and_failed_list_read_back_from_another_cache() {
    check!().with_type::<Stores>().for_each(|stores| {
        if STORES.spend() {
            let outcome = Block::on(stores.check());
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    });
}

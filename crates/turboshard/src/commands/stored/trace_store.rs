//! Uploads the traces a shard recorded as one bundle, and reads the bundles of
//! recent runs back, through the cache that holds the run's plan.

mod environment;
mod tally;

use futures::StreamExt as _;
use turboshard_plan::{RunAttempt, RunId, ShardName};
use turboshard_turbo::{BundleKey, RecordedTrace, Trace, TraceBundle};

use self::tally::UploadOutcome;
pub use self::tally::UploadTally;
use super::plan_caches::PlanCache;
use crate::logging::PHASE_TARGET;

/// The name the plan job stores the traces it carries forward under, in place
/// of a shard's name.
const CARRIED_SHARD: &str = "(carried)";

/// How many bundle reads run at once.
const READ_CONCURRENCY: usize = 16;

/// # Recent Run Shards
///
/// A recent run attempt and the names of the shards its plan lists, which
/// tell a reader which bundles the run may have stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecentShards {
    /// The run.
    pub run: RunId,
    /// The attempt that stored the plan.
    pub attempt: RunAttempt,
    /// The shards of the plan.
    pub shards: Vec<ShardName>,
}

/// # Trace Store
///
/// The cache that holds a run's plan, used as the store of task traces. Each
/// shard stores its traces as one bundle under the run, the attempt and its
/// name, and the plan job stores the traces it carries forward under a fixed
/// name, so a later run reads a recent run's traces with one request per
/// shard.
#[derive(Debug, Clone)]
pub struct TraceStore {
    /// The cache that holds the entries.
    cache: PlanCache,
    /// The repository in `owner/name` form.
    repository: String,
}

impl TraceStore {
    /// Stores bundles and reads them back in `cache`, for `repository`.
    pub(crate) const fn new(cache: PlanCache, repository: String) -> Self {
        Self { cache, repository }
    }

    /// Builds the key of a bundle.
    fn build_bundle_key(
        &self,
        run: RunId,
        attempt: RunAttempt,
        shard: ShardName,
    ) -> BundleKey {
        BundleKey {
            repository: self.repository.clone(),
            run,
            attempt,
            shard,
        }
    }

    /// Stores the traces of `traces` that have no hazard as the bundle of
    /// `shard`, and waits until the cache holds it. A bundle the cache
    /// refuses is logged and counted, not retried.
    pub(crate) async fn upload_traces(
        &self,
        at: (RunId, RunAttempt),
        shard: &ShardName,
        traces: &[RecordedTrace],
    ) -> UploadTally {
        let bundle = TraceBundle::bundle_uploadable(traces);
        traces
            .iter()
            .filter(|recorded| !recorded.is_uploadable())
            .for_each(|recorded| {
                tracing::info!(
                    target: PHASE_TARGET,
                    "trace of {} held back: {:?}",
                    recorded.trace.identity.task,
                    recorded.hazards
                );
            });
        let tally = (0..traces.len()).fold(
            UploadTally::default(),
            |tally, position| {
                let kept = position < bundle.traces.len();
                tally.count(if kept {
                    UploadOutcome::Stored
                } else {
                    UploadOutcome::HeldBack
                })
            },
        );
        let key = self.build_bundle_key(at.0, at.1, shard.clone());
        let stored = self.put_bundle_and_finish(&key, &bundle).await;
        stored.map_or_else(
            |error| {
                tracing::warn!("couldn't store the traces: {error:#}");
                tally.fail_stored()
            },
            |()| tally,
        )
    }

    /// Stores the traces the plan job carries into this run, so that later
    /// runs still find them.
    pub(crate) async fn carry_traces(
        &self,
        at: (RunId, RunAttempt),
        traces: Vec<Trace>,
    ) -> eyre::Result<()> {
        let key = self.build_bundle_key(at.0, at.1, ShardName::from(CARRIED_SHARD));
        self.put_bundle_and_finish(&key, &TraceBundle { traces }).await
    }

    /// Stores a bundle and waits until the cache holds it.
    async fn put_bundle_and_finish(
        &self,
        key: &BundleKey,
        bundle: &TraceBundle,
    ) -> eyre::Result<()> {
        self.cache.put_bundle(key, bundle).await?;
        self.cache.finish_uploads().await
    }

    /// # Read Recent Traces
    ///
    /// Reads the bundles that each of `runs` may have stored, a few at a time,
    /// and gives their traces in the order of `runs` and then of each run's
    /// shards, with the carried bundle last. A bundle that is missing or that
    /// the cache cannot give is skipped.
    pub async fn read_recent_traces(&self, runs: &[RecentShards]) -> Vec<Trace> {
        let keys: Vec<BundleKey> = runs
            .iter()
            .flat_map(|recent| {
                recent
                    .shards
                    .iter()
                    .cloned()
                    .chain(std::iter::once(ShardName::from(CARRIED_SHARD)))
                    .map(|shard| {
                        self.build_bundle_key(recent.run, recent.attempt, shard)
                    })
            })
            .collect();
        futures::stream::iter(keys)
            .map(|key| async move {
                self.cache.read_bundle(&key).await.unwrap_or_else(|error| {
                    tracing::warn!("couldn't read a trace bundle: {error:#}");
                    None
                })
            })
            .buffered(READ_CONCURRENCY)
            .flat_map(|bundle| {
                futures::stream::iter(
                    bundle.map(|bundle| bundle.traces).unwrap_or_default(),
                )
            })
            .collect()
            .await
    }
}

#[cfg(test)]
mod trace_store_tests;

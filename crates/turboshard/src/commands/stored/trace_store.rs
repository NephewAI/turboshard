//! Uploads the traces a shard records in parts as they arrive, and reads the
//! bundles of recent runs back, through the cache that holds the run's plan.

mod bundle_judge;
mod bundle_reader;
mod environment;
mod part_limits;
mod part_uploader;
mod tally;

use std::future::Future;

use tokio::sync::mpsc;
use turboshard_plan::{RunAttempt, RunId, ShardName};
use turboshard_turbo::{
    BundleKey, BundlePart, HeadView, StoredBundle, StoredTrace, TraceFindings,
    TraceJudging,
};

use self::bundle_judge::judge_arriving;
use self::bundle_reader::BundleReader;
pub(crate) use self::part_limits::PartLimits;
pub use self::tally::UploadTally;
use super::plan_caches::PlanCache;

/// The name the plan job stores the traces it carries forward under, in place
/// of a shard's name.
const CARRIED_SHARD: &str = "(carried)";

/// How many read bundles wait for the plan to say which traces it needs.
const READ_AHEAD: usize = 1;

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
/// shard stores its traces as numbered bundles under the run, the attempt and
/// its name, and the plan job stores the traces it carries forward under a
/// fixed name, so a later run reads a recent run's traces from the shard names
/// alone.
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

    /// Builds the key of the first part of a bundle.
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
            part: BundlePart::default(),
        }
    }

    /// Queues the traces the plan job carries into this run, so that later
    /// runs still find them; the caller finishes the uploads.
    pub(crate) async fn carry_traces(
        &self,
        at: (RunId, RunAttempt),
        traces: Vec<StoredTrace>,
    ) -> eyre::Result<()> {
        let key =
            self.build_bundle_key(at.0, at.1, ShardName::from(CARRIED_SHARD));
        self.cache.put_bundle(&key, &StoredBundle { traces }).await
    }

    /// # Read Recent Traces
    ///
    /// Reads the bundles that each of `runs` may have stored, a few at a time,
    /// in the order of `runs`, then of each run's shards with the carried
    /// bundle last, then of each shard's parts up to the first missing one.
    /// Each bundle is judged as it arrives, once `judging`
    /// resolves, and dropped, so only a few bundles are in memory at a time,
    /// and a task whose candidate holds skips its later candidates undecoded. A
    /// bundle that is missing or that the cache cannot give is skipped.
    pub async fn read_recent_traces<Head: HeadView>(
        &self,
        runs: &[RecentShards],
        judging: impl Future<Output = TraceJudging<Head>>,
    ) -> TraceFindings {
        let (sender, receiver) = mpsc::channel(READ_AHEAD);
        let keys = self.list_bundle_keys(runs);
        let judged = judge_arriving(receiver, keys.len(), judging);
        let reader = BundleReader(&self.cache);
        let sending = reader.send_bundles(keys, sender);
        futures::future::join(sending, judged).await.1
    }

    /// Lists the first keys of the bundles `runs` may have stored, in reading
    /// order.
    fn list_bundle_keys(&self, runs: &[RecentShards]) -> Vec<BundleKey> {
        runs.iter()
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
            .collect()
    }
}

#[cfg(test)]
mod trace_store_tests;

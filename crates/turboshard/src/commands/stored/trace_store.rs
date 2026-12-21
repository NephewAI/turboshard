//! Uploads the traces a shard recorded as one bundle, and reads the bundles of
//! recent runs back, through the cache that holds the run's plan.

mod bundle_reader;
mod environment;
mod tally;

use std::future::Future;

use futures::StreamExt as _;
use tokio::sync::mpsc;
use turboshard_plan::{RunAttempt, RunId, ShardName};
use turboshard_turbo::{
    BundleKey, RecordedTrace, StoredBundle, StoredTrace, TraceBundle,
    TraceCandidates, TraceWanted,
};

use self::bundle_reader::BundleReader;
pub use self::tally::UploadTally;
use super::plan_caches::PlanCache;

/// The name the plan job stores the traces it carries forward under, in place
/// of a shard's name.
const CARRIED_SHARD: &str = "(carried)";

/// How many read bundles wait for the plan to say which traces it needs.
const READ_AHEAD: usize = 4;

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
        let tally = UploadTally::tally_bundle(traces, bundle.traces.len());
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
    /// in the order of `runs` and then of each run's shards, with the carried
    /// bundle last. It keeps the traces that `wanted` names once it resolves
    /// and drops the rest undecoded, so only a few bundles are in memory at a
    /// time. A bundle that is missing or that the cache cannot give is
    /// skipped.
    pub async fn read_recent_traces(
        &self,
        runs: &[RecentShards],
        wanted: impl Future<Output = TraceWanted>,
    ) -> TraceCandidates {
        let (sender, receiver) = mpsc::channel(READ_AHEAD);
        let keeping = async {
            let wanted = wanted.await;
            futures::stream::unfold(receiver, |mut receiver| async move {
                receiver.recv().await.map(|bundle| (bundle, receiver))
            })
            .fold(TraceCandidates::default(), |kept, bundle| {
                futures::future::ready(kept.keep_wanted(bundle, &wanted))
            })
            .await
        };
        let reader = BundleReader(&self.cache);
        let sending = reader.send_bundles(self.list_bundle_keys(runs), sender);
        futures::future::join(sending, keeping).await.1
    }

    /// Lists the keys of the bundles `runs` may have stored, in reading order.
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

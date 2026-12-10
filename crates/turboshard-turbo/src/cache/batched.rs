//! Looks up many task hashes in the remote cache at once, in concurrent
//! batches.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use futures::{StreamExt, stream};
use turborepo_cache::CacheHitMetadata;
use turboshard_plan::TaskHash;

use super::{CacheLookup, RemoteCache};

/// The number of hashes sent in each `POST /v8/artifacts` request.
const HASHES_PER_BATCH: usize = 100;

/// The number of batch requests in flight at the same time: each is an HTTP/1.1
/// connection, and Vercel's artifact rate limits allow them all at once.
const BATCHES_IN_FLIGHT: usize = 128;

/// The warning that the log shows when no hash hit the remote cache.
const NO_HIT: &str = "no hash hit the remote cache: turbo's lookup turns \
    a refused token or an outage into misses, so the plan can't tell which, \
    and every task runs";

impl RemoteCache {
    /// # Look Up Hashes
    ///
    /// Asks the remote cache about each distinct hash once, in batches of 100
    /// with up to 128 batches in flight, and answers hit or miss per hash. Logs
    /// a warning when none hit.
    pub async fn lookup_hashes(
        &self,
        hashes: &[TaskHash],
    ) -> BTreeMap<TaskHash, CacheLookup> {
        let unique: BTreeSet<&TaskHash> = hashes.iter().collect();
        let unique: Vec<String> =
            unique.into_iter().map(ToString::to_string).collect();
        let answers: BTreeMap<TaskHash, CacheLookup> =
            stream::iter(unique.chunks(HASHES_PER_BATCH))
                .map(|batch| self.ask_batch(batch))
                .buffer_unordered(BATCHES_IN_FLIGHT)
                .flat_map(stream::iter)
                .collect()
                .await;
        if is_total_miss(answers.values()) {
            tracing::warn!("{NO_HIT}");
        }
        answers
    }

    /// Asks turbo's cache about one batch of hashes and pairs each hash with
    /// its answer.
    async fn ask_batch(
        &self,
        batch: &[String],
    ) -> Vec<(TaskHash, CacheLookup)> {
        let hits = self.cache.batch_exists(batch).await;
        let lookup = |hit: Option<CacheHitMetadata>| {
            hit.map_or(CacheLookup::Miss, |hit| {
                CacheLookup::Hit(Duration::from_millis(hit.time_saved))
            })
        };
        let answers = hits.into_iter().map(lookup);
        batch
            .iter()
            .map(|hash| TaskHash::from(hash.as_str()))
            .zip(answers)
            .collect()
    }
}

/// Reports whether at least one hash was asked and every one of them missed.
pub(super) fn is_total_miss<'a>(
    lookups: impl Iterator<Item = &'a CacheLookup>,
) -> bool {
    let missed = lookups.map(|lookup| *lookup == CacheLookup::Miss);
    missed.reduce(|all, one| all && one).unwrap_or(false)
}

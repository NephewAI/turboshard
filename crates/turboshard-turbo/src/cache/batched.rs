//! Hit lookups against the remote cache, in batches.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use futures::{StreamExt, stream};
use turborepo_cache::CacheHitMetadata;
use turboshard_plan::TaskHash;

use super::{CacheLookup, RemoteCache};

/// Hashes per `POST /v8/artifacts`.
const HASHES_PER_BATCH: usize = 100;

/// Batches asked at once.
const BATCHES_IN_FLIGHT: usize = 16;

/// What the log says when nothing hit.
const NO_HIT: &str = "no hash hit the remote cache: turbo's lookup turns \
    a refused token or an outage into misses, so the plan can't tell which, \
    and every task runs";

impl RemoteCache {
    /// Hit or miss for every hash once, in batches of 100, 16 at a time.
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

    /// One batch of hashes, answered from turbo's cache.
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

/// Whether some hashes were asked and none of them hit.
pub(super) fn is_total_miss<'a>(
    lookups: impl Iterator<Item = &'a CacheLookup>,
) -> bool {
    let missed = lookups.map(|lookup| *lookup == CacheLookup::Miss);
    missed.reduce(|all, one| all && one).unwrap_or(false)
}

//! Hit lookups in batches.

use std::collections::{BTreeMap, BTreeSet};

use futures::{StreamExt, stream};
use turborepo_cache::CacheHitMetadata;
use turboshard_plan::{DurationMillis, TaskHash};

use super::{CacheLookup, HashAnswers, RemoteCache};

/// Hashes per `POST /v8/artifacts`.
const BATCH: usize = 100;

/// Batches asked at once.
const IN_FLIGHT: usize = 16;

/// What the log says when nothing hit.
const NO_HIT: &str = "no hash hit the remote cache: turbo's lookup turns \
    a refused token or an outage into misses, so the plan can't tell which, \
    and every task runs";

/// Lookups against one remote cache.
struct LookupBatches<'a>(&'a RemoteCache);

impl LookupBatches<'_> {
    /// Hit or miss for every hash once.
    async fn lookup_hashes(&self, hashes: &[TaskHash]) -> HashAnswers {
        let unique: BTreeSet<&TaskHash> = hashes.iter().collect();
        let unique: Vec<String> =
            unique.into_iter().map(ToString::to_string).collect();
        let answers: BTreeMap<TaskHash, CacheLookup> =
            stream::iter(unique.chunks(BATCH))
                .map(|batch| self.ask_batch(batch))
                .buffer_unordered(IN_FLIGHT)
                .flat_map(stream::iter)
                .collect()
                .await;
        let hit = |lookup: &CacheLookup| matches!(lookup, CacheLookup::Hit(_));
        if !answers.is_empty() && !answers.values().any(hit) {
            tracing::warn!("{NO_HIT}");
        }
        HashAnswers(answers)
    }

    /// One batch of hashes, answered from turbo's cache.
    async fn ask_batch(
        &self,
        batch: &[String],
    ) -> Vec<(TaskHash, CacheLookup)> {
        let hits = self.0.cache.batch_exists(batch).await;
        let lookup = |hit: Option<CacheHitMetadata>| {
            hit.map_or(CacheLookup::Miss, |hit| {
                CacheLookup::Hit(DurationMillis(hit.time_saved))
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

impl RemoteCache {
    /// Hit or miss for every hash once, in batches of 100, 16 at a time.
    pub async fn lookup_hashes(&self, hashes: &[TaskHash]) -> HashAnswers {
        LookupBatches(self).lookup_hashes(hashes).await
    }
}

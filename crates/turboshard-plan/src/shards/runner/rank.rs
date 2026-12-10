//! The upward rank of each task that one shard runs.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use super::renderer::ShardRenderer;
use crate::rules::datalog::ShardRanks;

impl ShardRenderer<'_, '_> {
    /// Maps each task of the shard to its rank, counting only the dependents
    /// that run in the same shard.
    pub(super) fn rank_runs(
        &self,
        runs: &BTreeSet<usize>,
    ) -> BTreeMap<usize, Duration> {
        let weights = runs.iter().filter_map(|at| {
            Some((*at, self.prepared.weights.get(*at)?.duration))
        });
        let waits = runs.iter().flat_map(|prior| {
            let all = self.dependents.get(prior).into_iter().flatten();
            let within = all.filter(|task| runs.contains(task));
            within.map(move |task| (*task, *prior))
        });
        ShardRanks::rank_tasks(weights.collect(), waits.collect())
    }
}

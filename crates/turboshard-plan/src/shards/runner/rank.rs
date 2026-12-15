//! The start rank of each task that one shard runs: its promotion and its
//! upward rank.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use super::renderer::ShardRenderer;
use crate::rules::datalog::ShardRanks;
use crate::shards::matrix::TaskPromotion;

/// Where a task starts among the ready tasks of its shard: promoted tasks
/// first, and within each group the highest upward rank first.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct StartRank {
    /// Whether the task starts before every regular task.
    pub(super) promotion: TaskPromotion,
    /// The task's own time plus the largest rank among the tasks of the shard
    /// that wait for it.
    pub(super) rank: Duration,
}

impl ShardRenderer<'_, '_> {
    /// Maps each task of the shard to its start rank, counting only the
    /// dependents that run in the same shard.
    pub(super) fn rank_runs(
        &self,
        runs: &BTreeSet<usize>,
    ) -> BTreeMap<usize, StartRank> {
        let weights = runs.iter().filter_map(|at| {
            Some((*at, self.prepared.weights.get(*at)?.duration))
        });
        let waits = runs.iter().flat_map(|prior| {
            let all = self.dependents.get(prior).into_iter().flatten();
            let within = all.filter(|task| runs.contains(task));
            within.map(move |task| (*task, *prior))
        });
        let ranks = ShardRanks::rank_tasks(weights.collect(), waits.collect());
        ranks
            .into_iter()
            .filter_map(|(at, rank)| {
                let promotion = self.decide_promotion_at(at)?;
                Some((at, StartRank { promotion, rank }))
            })
            .collect()
    }

    /// Decides whether the task at a position is promoted, or returns `None`
    /// past the last task.
    fn decide_promotion_at(&self, at: usize) -> Option<TaskPromotion> {
        let request = self.prepared.request;
        let (id, _) = self.prepared.find_task_at(at)?;
        let weight = self.prepared.weights.get(at)?;
        Some(request.failure_rates.decide_promotion(
            id,
            weight.duration,
            request.failure_threshold,
        ))
    }
}

//! The upward rank of each task that one shard runs.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use super::renderer::ShardRenderer;

impl ShardRenderer<'_, '_> {
    /// Maps each task of the shard to its rank: its own time plus the largest
    /// rank among the shard's tasks that wait for it. A task's dependents hold
    /// strictly fewer dependents than it, so one pass in that order sees every
    /// dependent's rank first.
    pub(super) fn rank_runs(
        &self,
        runs: &BTreeSet<usize>,
    ) -> BTreeMap<usize, Duration> {
        let within = |at: &usize| {
            let all = self.dependents.get(at).into_iter().flatten();
            all.filter(|other| runs.contains(other)).copied()
        };
        let mut order: Vec<usize> = runs.iter().copied().collect();
        order.sort_by_key(|at| within(at).count());
        order.into_iter().fold(BTreeMap::new(), |mut ranks, at| {
            let above = within(&at).filter_map(|other| ranks.get(&other));
            let above = above.max().copied().unwrap_or_default();
            let own = self.prepared.weights.get(at).map(|w| w.duration);
            ranks.insert(at, own.unwrap_or_default().saturating_add(above));
            ranks
        })
    }
}

//! The upward rank of each task a shard runs, folded from the program's
//! relations.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use super::{PlanRules, group_pairs};

impl PlanRules {
    /// Maps the position of each running task, kept or waited for, to its
    /// rank: its own time plus the largest rank among the kept tasks that wait
    /// for it. A task's dependents hold strictly fewer dependents than it, so
    /// one pass in that order sees every dependent's rank first.
    pub(crate) fn list_task_ranks(&self) -> BTreeMap<usize, Duration> {
        let chain = self.wait_chain.iter();
        let dependents =
            group_pairs(chain.map(|(task, prior)| (*prior, *task)));
        let own: BTreeMap<usize, Duration> = self
            .task_weight
            .iter()
            .map(|(at, time, _)| (*at, *time))
            .collect();
        let waited = dependents
            .keys()
            .filter(|at| self.scripted_task.contains(&(**at,)));
        let mut running: Vec<usize> = waited
            .copied()
            .chain(self.kept_task.iter().map(|(at,)| *at))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        running.sort_by_key(|at| dependents.get(at).map_or(0, BTreeSet::len));
        running.into_iter().fold(BTreeMap::new(), |mut ranks, at| {
            let above = dependents.get(&at).into_iter().flatten();
            let above = above.filter_map(|dependent| ranks.get(dependent));
            let above = above.max().copied().unwrap_or_default();
            let time = own.get(&at).copied().unwrap_or_default();
            ranks.insert(at, time.saturating_add(above));
            ranks
        })
    }
}

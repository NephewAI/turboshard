//! Where every runner of a placement comes from.

use std::collections::{BTreeMap, BTreeSet};

use crate::names::{JobGroup, PoolName};
use crate::note::PlanNote;
use crate::routing::PoolIndex;
use crate::runner_count::RunnerCount;

/// Where every runner of a placement comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedRunners {
    /// Each slot's pool name.
    pub(super) names: Vec<PoolName>,
    /// Each class's job group.
    pub(super) groups: Vec<JobGroup>,
    /// Each class's runners, by pool.
    pub(crate) runners: Vec<Vec<PoolIndex>>,
    /// What each group's formula wanted.
    pub(super) wanted: BTreeMap<JobGroup, RunnerCount>,
    /// Pools whose full fleets were queued on.
    pub(super) queued: BTreeSet<PoolIndex>,
    /// Warnings.
    pub(super) notes: Vec<PlanNote>,
}

impl PlacedRunners {
    /// Every runner of every class.
    #[must_use]
    pub fn total_runners(&self) -> RunnerCount {
        RunnerCount::from_shards(self.runners.iter().map(Vec::len).sum())
    }

    /// Runners that come from one pool.
    #[must_use]
    pub fn runners_on(&self, pool: &PoolName) -> RunnerCount {
        let total = self
            .runners
            .iter()
            .flatten()
            .filter(|at| self.names.get(at.0) == Some(pool))
            .count();
        RunnerCount::from_shards(total)
    }

    /// Runners of each class, in class order.
    #[must_use]
    pub fn runners_per_class(&self) -> Vec<RunnerCount> {
        let count =
            |runners: &Vec<PoolIndex>| RunnerCount::from_shards(runners.len());
        self.runners.iter().map(count).collect()
    }

    /// Runners of each job group.
    #[must_use]
    pub fn runners_per_group(&self) -> BTreeMap<JobGroup, RunnerCount> {
        let groups = self.groups.iter().zip(&self.runners);
        let totals = groups.fold(
            BTreeMap::<&JobGroup, usize>::new(),
            |mut totals, (group, runners)| {
                let total = totals.entry(group).or_default();
                *total = total.saturating_add(runners.len());
                totals
            },
        );
        totals
            .into_iter()
            .map(|(group, total)| {
                (group.clone(), RunnerCount::from_shards(total))
            })
            .collect()
    }
}

//! The facts the rules start from, and the answers they reach.

use std::collections::{BTreeMap, BTreeSet};

use bolero_generator::{TypeGenerator, produce};

use super::Rules;
use super::index::{CapIx, PackageIx, PoolIx, TaskIx, Weighed};

/// The facts one plan's rules start from.
#[derive(Debug, Clone, Default, TypeGenerator)]
pub(crate) struct Facts {
    /// The tasks the plan keeps.
    #[generator(produce::<Vec<_>>().with().len(0usize..=6))]
    pub(crate) tasks: Vec<TaskIx>,
    /// Capabilities each task and its package's tags name.
    #[generator(produce::<Vec<_>>().with().len(0usize..=8))]
    pub(crate) tagged: Vec<(TaskIx, CapIx)>,
    /// Pools each task and its package's tags pin it to.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub(crate) pinned: Vec<(TaskIx, PoolIx)>,
    /// A task and a dependency of it that missed the cache.
    #[generator(produce::<Vec<_>>().with().len(0usize..=8))]
    pub(crate) missed: Vec<(TaskIx, TaskIx)>,
    /// A kept task and a kept task it reaches through missed ones.
    #[generator(produce::<Vec<_>>().with().len(0usize..=8))]
    pub(crate) planned: Vec<(TaskIx, TaskIx)>,
    /// Each task's package.
    #[generator(produce::<Vec<_>>().with().len(0usize..=6))]
    pub(crate) packages: Vec<(TaskIx, PackageIx)>,
    /// The weight of each scripted task.
    #[generator(produce::<Vec<_>>().with().len(0usize..=6))]
    pub(crate) weights: Vec<(TaskIx, Weighed)>,
    /// The heaviness a shared prerequisite must beat; none turns the rule off.
    pub(crate) threshold: Option<Weighed>,
    /// Capabilities that are hosts.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub(crate) hosts: Vec<CapIx>,
    /// The pools of the profile.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub(crate) pools: Vec<PoolIx>,
    /// Host capabilities each pool has.
    #[generator(produce::<Vec<_>>().with().len(0usize..=6))]
    pub(crate) has: Vec<(PoolIx, CapIx)>,
    /// Capabilities each pool refuses.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub(crate) refuses: Vec<(PoolIx, CapIx)>,
}

/// What the rules concluded, in sorted collections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Answers {
    /// Capabilities each task needs, its prerequisites' included.
    pub(crate) needs: BTreeMap<TaskIx, BTreeSet<CapIx>>,
    /// Pools each task is pinned to, its prerequisites' included.
    pub(crate) pinned: BTreeMap<TaskIx, BTreeSet<PoolIx>>,
    /// Pools each kept task may run on.
    pub(crate) eligible: BTreeMap<TaskIx, BTreeSet<PoolIx>>,
    /// The smallest task of each kept task's unit.
    pub(crate) roots: BTreeMap<TaskIx, TaskIx>,
}

/// Groups pairs by their first element into sorted sets.
fn grouped<A: Ord + Copy, B: Ord + Copy>(
    pairs: impl Iterator<Item = (A, B)>,
) -> BTreeMap<A, BTreeSet<B>> {
    let mut groups: BTreeMap<A, BTreeSet<B>> = BTreeMap::new();
    for (key, value) in pairs {
        groups.entry(key).or_default().insert(value);
    }
    groups
}

impl Facts {
    /// Runs the rules to a fixed point.
    pub(crate) fn solve(&self) -> Answers {
        let mut rules = Rules {
            task: self.tasks.iter().map(|task| (*task,)).collect(),
            tagged: self.tagged.clone(),
            pin: self.pinned.clone(),
            missed: self.missed.clone(),
            planned: self.planned.clone(),
            package: self.packages.clone(),
            weight: self.weights.clone(),
            threshold: self.threshold.iter().map(|limit| (*limit,)).collect(),
            host: self.hosts.iter().map(|cap| (*cap,)).collect(),
            pool: self.pools.iter().map(|pool| (*pool,)).collect(),
            has: self.has.clone(),
            refuses: self.refuses.clone(),
            ..Rules::default()
        };
        rules.run();
        Answers {
            needs: grouped(rules.needs.iter().copied()),
            pinned: grouped(rules.pinned.iter().copied()),
            eligible: grouped(rules.eligible.iter().copied()),
            roots: rules.root.iter().copied().collect(),
        }
    }
}

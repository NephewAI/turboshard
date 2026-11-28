//! The facts the rules start from, and the answers they reach.

use std::collections::{BTreeMap, BTreeSet};

use bolero_generator::{TypeGenerator, produce};

use super::PlanRules;
use super::index::{CapIx, PackageIx, PoolIx, TaskIx, WeighedMillis};

/// The facts one plan's rules start from.
#[derive(Debug, Clone, Default, TypeGenerator)]
pub(crate) struct RuleFacts {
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
    pub(crate) weights: Vec<(TaskIx, WeighedMillis)>,
    /// The heaviness a shared prerequisite must beat; none turns the rule off.
    pub(crate) threshold: Option<WeighedMillis>,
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
pub(crate) struct RuleAnswers {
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
fn group_pairs<A: Ord + Copy, B: Ord + Copy>(
    pairs: impl Iterator<Item = (A, B)>,
) -> BTreeMap<A, BTreeSet<B>> {
    pairs.fold(
        BTreeMap::<A, BTreeSet<B>>::new(),
        |mut groups, (key, value)| {
            groups.entry(key).or_default().insert(value);
            groups
        },
    )
}

impl RuleFacts {
    /// Runs the rules to a fixed point.
    pub(crate) fn solve_rules(self) -> RuleAnswers {
        let mut rules = PlanRules {
            task: self.tasks.iter().map(|task| (*task,)).collect(),
            tagged: self.tagged,
            pin: self.pinned,
            missed: self.missed,
            planned: self.planned,
            package: self.packages,
            weight: self.weights,
            threshold: self.threshold.iter().map(|limit| (*limit,)).collect(),
            host: self.hosts.iter().map(|cap| (*cap,)).collect(),
            pool: self.pools.iter().map(|pool| (*pool,)).collect(),
            has: self.has,
            refuses: self.refuses,
            ..PlanRules::default()
        };
        rules.run();
        RuleAnswers {
            needs: group_pairs(rules.needs.iter().copied()),
            pinned: group_pairs(rules.pinned.iter().copied()),
            eligible: group_pairs(rules.eligible.iter().copied()),
            roots: rules.root.iter().copied().collect(),
        }
    }
}

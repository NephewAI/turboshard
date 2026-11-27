//! The planner's rules over one plan's facts, as one Datalog program.

use std::collections::{BTreeMap, BTreeSet};

use ascent::aggregators::min;
use ascent::ascent;
use bolero_generator::{TypeGenerator, produce};

/// A task, by position in the request.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, TypeGenerator,
)]
pub(crate) struct TaskIx(#[generator(0..6usize)] pub(crate) usize);

/// A capability, by position in the sorted names.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, TypeGenerator,
)]
pub(crate) struct CapIx(#[generator(0..4usize)] pub(crate) usize);

/// A pool, by position in the profile.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, TypeGenerator,
)]
pub(crate) struct PoolIx(#[generator(0..3usize)] pub(crate) usize);

/// A package, by first appearance.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, TypeGenerator,
)]
pub(crate) struct PackageIx(#[generator(0..3usize)] pub(crate) usize);

/// Milliseconds of a task's weight.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, TypeGenerator,
)]
pub(crate) struct Weighed(#[generator(0..90_000u64)] pub(crate) u64);

ascent! {
    /// The planner's rules over one plan's facts.
    pub(crate) struct Rules;

    relation task(TaskIx);
    relation tagged(TaskIx, CapIx);
    relation pin(TaskIx, PoolIx);
    relation missed(TaskIx, TaskIx);
    relation planned(TaskIx, TaskIx);
    relation package(TaskIx, PackageIx);
    relation weight(TaskIx, Weighed);
    relation threshold(Weighed);
    relation host(CapIx);
    relation pool(PoolIx);
    relation has(PoolIx, CapIx);
    relation refuses(PoolIx, CapIx);

    relation needs(TaskIx, CapIx);
    relation pinned(TaskIx, PoolIx);
    relation lacks(TaskIx, PoolIx);
    relation blocked(TaskIx, PoolIx);
    relation foreign(TaskIx, PoolIx);
    relation eligible(TaskIx, PoolIx);
    relation candidate(TaskIx, TaskIx);
    relation heavy(TaskIx);
    relation hosts_differ(TaskIx, TaskIx);
    #[ds(ascent_byods_rels::eqrel)]
    relation joined(TaskIx, TaskIx);
    relation member(TaskIx, TaskIx);
    relation root(TaskIx, TaskIx);

    needs(task, cap) <-- tagged(task, cap);
    needs(task, cap) <--
        missed(task, prerequisite), needs(prerequisite, cap);

    pinned(task, pool) <-- pin(task, pool);
    pinned(task, pool) <--
        missed(task, prerequisite), pinned(prerequisite, pool);

    lacks(task, pool) <--
        task(task), needs(task, cap), host(cap), pool(pool),
        !has(pool, cap);
    blocked(task, pool) <--
        task(task), needs(task, cap), refuses(pool, cap);
    foreign(task, pool) <--
        task(task), pinned(task, wanted), pool(pool), if wanted != pool;
    eligible(task, pool) <--
        task(task), pool(pool),
        !lacks(task, pool), !blocked(task, pool), !foreign(task, pool);

    candidate(task, dependency) <--
        task(task), task(dependency), planned(task, dependency),
        package(task, shared), package(dependency, shared);
    candidate(first, second) <--
        task(first), task(second), missed(first, prerequisite),
        missed(second, prerequisite), heavy(prerequisite);
    heavy(prerequisite) <--
        weight(prerequisite, ms), threshold(limit), if ms > limit;

    hosts_differ(task, other) <--
        candidate(task, other), needs(task, cap), host(cap),
        !needs(other, cap);
    hosts_differ(task, other) <--
        candidate(task, other), needs(other, cap), host(cap),
        !needs(task, cap);

    joined(task, other) <-- candidate(task, other), !hosts_differ(task, other);
    member(task, task) <-- task(task);
    member(task, other) <-- joined(task, other);
    root(task, smallest) <--
        task(task), agg smallest = min(other) in member(task, other);
}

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

#[cfg(test)]
mod tests;

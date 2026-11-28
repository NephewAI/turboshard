//! The planner's rules over one plan's facts, as one Datalog program.

mod index;
mod solve;

use ascent::aggregators::min;
use ascent::ascent;

pub(crate) use index::{CapIx, PackageIx, PoolIx, TaskIx, WeighedMillis};
pub(crate) use solve::{RuleAnswers, RuleFacts};

ascent! {
    /// The planner's rules over one plan's facts.
    pub(crate) struct PlanRules;

    relation task(TaskIx);
    relation tagged(TaskIx, CapIx);
    relation pin(TaskIx, PoolIx);
    relation missed(TaskIx, TaskIx);
    relation planned(TaskIx, TaskIx);
    relation package(TaskIx, PackageIx);
    relation weight(TaskIx, WeighedMillis);
    relation threshold(WeighedMillis);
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
        planned(task, dependency), task(task), task(dependency),
        package(task, shared), package(dependency, shared);
    candidate(first, second) <--
        heavy(prerequisite), missed(first, prerequisite),
        missed(second, prerequisite), task(first), task(second);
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

#[cfg(test)]
mod tests;

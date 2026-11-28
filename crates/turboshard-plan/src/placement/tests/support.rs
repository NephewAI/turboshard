//! Placement helpers: cut-down classes and what the runners took.

use super::*;
use crate::profile::TaskConcurrency;
use crate::time::DurationMillis;

/// The placement with every class cut to a few units, so classes fill up.
pub(super) fn shrink_classes(
    placement: &RunnerPlacement,
    cut: u8,
) -> RunnerPlacement {
    let mut placement = placement.clone();
    placement.classes.iter_mut().for_each(|class| {
        class.units.truncate(usize::from(cut % 3).saturating_add(1));
    });
    placement
}

/// How many runners each slot gave.
pub(super) fn taken_per_slot(
    placement: &RunnerPlacement,
    placed: &PlacedRunners,
) -> Vec<usize> {
    let all = placed.runners.iter().flatten();
    (0..placement.slots.len())
        .map(|at| all.clone().filter(|pool| pool.0 == at).count())
        .collect()
}

/// Whether one of the class's pools still has a free runner after placing.
pub(super) fn has_room(
    class: &RoutingClass,
    placement: &RunnerPlacement,
    taken: &[usize],
) -> bool {
    class.best_pools().any(|pool| {
        let free = placement.slots.get(pool.0).map(|slot| slot.free);
        let used = taken.get(pool.0).copied().unwrap_or(0);
        free.is_some_and(|free| free.is_none_or(|n| used < usize::from(n.0)))
    })
}

/// A group's planned time and how many classes it has.
pub(super) fn group_load(
    placement: &RunnerPlacement,
    group: &JobGroup,
) -> (DurationMillis, usize) {
    let own = placement.classes.iter().filter(|c| c.group == *group);
    let time: u64 = own.clone().map(|class| class.duration.0).sum();
    (DurationMillis(time), own.count())
}

/// The concurrency of the best pool any class of the group may use.
pub(super) fn best_concurrency(
    placement: &RunnerPlacement,
    group: &JobGroup,
) -> Option<TaskConcurrency> {
    let own = placement.classes.iter().filter(|c| c.group == *group);
    let pools = own.flat_map(RoutingClass::best_pools);
    let slots = pools.filter_map(|at| Some((at, placement.slots.get(at.0)?)));
    let best = slots.min_by(|(a, x), (b, y)| {
        x.pool.compare_precedence(&y.pool).then(a.cmp(b))
    });
    best.map(|(_, slot)| slot.pool.shard.concurrency)
}

/// The placement with class times scaled up, so groups want many runners.
pub(super) fn scale_up_classes(placement: &RunnerPlacement) -> RunnerPlacement {
    let mut placement = placement.clone();
    placement.classes.iter_mut().for_each(|class| {
        class.duration.0 = class.duration.0.saturating_mul(200);
    });
    placement
}

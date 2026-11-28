//! Placement helpers: cut-down classes and what the runners took.

use super::*;
use crate::profile::Concurrency;
use crate::runner_count::GroupMilliseconds;

/// The placement with every class cut to a few units, so classes fill up.
pub(super) fn small_classes(placement: &Placement, cut: u8) -> Placement {
    let mut placement = placement.clone();
    for class in &mut placement.classes {
        class.units.truncate(usize::from(cut % 3).saturating_add(1));
    }
    placement
}

/// How many runners each slot gave.
pub(super) fn taken(
    placement: &Placement,
    placed: &PlacedRunners,
) -> Vec<usize> {
    let all = placed.runners.iter().flatten();
    (0..placement.slots.len())
        .map(|at| all.clone().filter(|pool| pool.0 == at).count())
        .collect()
}

/// Whether one of the class's pools still has a free runner after placing.
pub(super) fn has_room(
    class: &Class,
    placement: &Placement,
    taken: &[usize],
) -> bool {
    class.pools().any(|pool| {
        let free = placement.slots.get(pool.0).map(|slot| slot.free);
        let used = taken.get(pool.0).copied().unwrap_or(0);
        free.is_some_and(|free| free.is_none_or(|n| used < usize::from(n.0)))
    })
}

/// A group's planned time and how many classes it has.
pub(super) fn group_load(
    placement: &Placement,
    group: &JobGroup,
) -> (GroupMilliseconds, usize) {
    let own = placement.classes.iter().filter(|c| c.group == *group);
    let time: u64 = own.clone().map(|class| class.duration.0).sum();
    let planned = u32::try_from(time).unwrap_or(u32::MAX);
    (GroupMilliseconds(planned), own.count())
}

/// The concurrency of the best pool any class of the group may use.
pub(super) fn best_concurrency(
    placement: &Placement,
    group: &JobGroup,
) -> Option<Concurrency> {
    let own = placement.classes.iter().filter(|c| c.group == *group);
    let pools = own.flat_map(Class::pools);
    let slots = pools.filter_map(|at| Some((at, placement.slots.get(at.0)?)));
    let best = slots
        .min_by(|(a, x), (b, y)| x.pool.precedence(&y.pool).then(a.cmp(b)));
    best.map(|(_, slot)| slot.pool.shard.concurrency)
}

/// The placement with class times scaled up, so groups want many runners.
pub(super) fn heavy(placement: &Placement) -> Placement {
    let mut placement = placement.clone();
    for class in &mut placement.classes {
        class.duration.0 = class.duration.0.saturating_mul(200);
    }
    placement
}

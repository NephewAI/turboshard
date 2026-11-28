//! Properties of how runners fill up.

use bolero::check;

use super::support::{best_concurrency, group_load, scale_up_classes};
use super::support::{has_room, shrink_classes, taken_per_slot};
use super::*;
use crate::free::FreeRunners;
use crate::pool::OnFull;

#[test]
fn a_group_gets_its_wanted_runners_unless_every_class_is_full_or_out_of_room() {
    check!()
        .with_type::<(RunnerPlacement, Option<MaxRunners>, u8)>()
        .for_each(|(placement, cap, cut)| {
            let placement = shrink_classes(placement, *cut);
            let Ok(placed) = placement.place_runners(*cap) else {
                return;
            };
            let taken = taken_per_slot(&placement, &placed);
            let per_class = placed.runners_per_class();
            assert_eq!(per_class.len(), placement.classes.len());
            let per_group = placed.runners_per_group();
            placed.wanted_runners().iter().for_each(|(group, wanted)| {
                let own = placement
                    .classes
                    .iter()
                    .zip(&per_class)
                    .filter(|(class, _)| class.group == *group);
                let total: usize =
                    own.clone().map(|(_, n)| usize::from(n.0)).sum();
                assert_eq!(
                    per_group.get(group),
                    Some(&RunnerCount::from_shards(total))
                );
                let open = own.clone().any(|(class, n)| {
                    usize::from(n.0) < class.units.len()
                        && has_room(class, &placement, &taken)
                });
                assert!(!open || total >= usize::from(wanted.0));
            });
        });
}

#[test]
fn extra_runners_go_to_the_class_with_the_most_time_per_runner() {
    check!()
        .with_type::<(RunnerPlacement, Option<MaxRunners>)>()
        .for_each(|(placement, cap)| {
            let placement = scale_up_classes(placement);
            let Ok(placed) = placement.place_runners(*cap) else {
                return;
            };
            let taken = taken_per_slot(&placement, &placed);
            let per_class = placed.runners_per_class();
            let shown = placement.classes.iter().zip(&per_class);
            let pairs = shown
                .clone()
                .flat_map(|x| shown.clone().map(move |y| (x, y)));
            let waiting = pairs.filter(|((x, have_x), (y, have_y))| {
                let waiting = usize::from(have_y.0) < y.units.len()
                    && has_room(y, &placement, &taken);
                x.group == y.group && have_x.0 >= 2 && waiting
            });
            waiting.for_each(|((x, have_x), (y, have_y))| {
                let busier = x.duration.0.saturating_mul(u64::from(have_y.0));
                let lighter = y
                    .duration
                    .0
                    .saturating_mul(u64::from(have_x.0.saturating_sub(1)));
                assert!(busier >= lighter);
            });
        });
}

#[test]
fn a_pool_queues_exactly_when_it_gave_more_than_it_had_free() {
    check!()
        .with_type::<(RunnerPlacement, Option<MaxRunners>, Vec<FreeRunners>)>()
        .for_each(|(placement, cap, free)| {
            let mut placement = placement.clone();
            let fleets = placement.slots.iter_mut().zip(free.iter().cycle());
            fleets.into_iter().for_each(|(slot, free)| {
                slot.free = Some(FreeRunners(free.0 % 3));
                slot.pool.on_full = OnFull::Queue;
            });
            let Ok(placed) = placement.place_runners(*cap) else {
                return;
            };
            let taken = taken_per_slot(&placement, &placed);
            placement.slots.iter().for_each(|slot| {
                let over =
                    placement.slots.iter().zip(&taken).any(|(other, used)| {
                        other.pool.name == slot.pool.name
                            && other
                                .free
                                .is_some_and(|free| *used > usize::from(free.0))
                    });
                assert_eq!(placed.queues_on(&slot.pool.name), over);
            });
        });
}

#[test]
fn a_groups_wanted_runners_follow_its_best_pools_concurrency() {
    check!()
        .with_type::<(RunnerPlacement, Option<MaxRunners>)>()
        .for_each(|(placement, cap)| {
            let Ok(placed) = placement.place_runners(*cap) else {
                return;
            };
            let ceiling = usize::from(cap.unwrap_or(MATRIX_LIMIT).as_count());
            placed.wanted_runners().iter().for_each(|(group, wanted)| {
                let (planned, classes) = group_load(placement, group);
                let best = best_concurrency(placement, group);
                let formula = best.map_or(0, |concurrency| {
                    usize::from(
                        RunnerCount::from_formula(planned, concurrency).0,
                    )
                });
                let want = formula.max(classes).min(ceiling);
                assert_eq!(usize::from(wanted.0), want);
            });
        });
}

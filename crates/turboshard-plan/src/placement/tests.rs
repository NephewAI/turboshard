//! Properties of placement.

use bolero::check;

mod fills;
mod scenarios;
mod support;

use super::*;
use crate::runner_count::RunnerCount;

#[test]
fn every_class_gets_a_runner_and_none_more_than_its_units() {
    check!()
        .with_type::<(RunnerPlacement, Option<MaxRunners>)>()
        .for_each(|(placement, cap)| {
            let Ok(placed) = placement.place_runners(*cap) else {
                return;
            };
            for (class, RunnerCount(runners)) in
                placement.classes.iter().zip(placed.runners_per_class())
            {
                assert!(runners >= 1);
                assert!(usize::from(runners) <= class.units.len());
            }
        });
}

#[test]
fn a_max_is_never_passed_and_a_group_never_passes_what_it_wanted() {
    check!()
        .with_type::<(RunnerPlacement, Option<MaxRunners>)>()
        .for_each(|(placement, cap)| {
            let Ok(placed) = placement.place_runners(*cap) else {
                return;
            };
            let limit = cap.map_or(256, MaxRunners::as_count);
            placed.runners_per_group().into_iter().for_each(
                |(group, RunnerCount(runners))| {
                    assert!(runners <= limit);
                    let wanted = placed
                        .wanted_runners()
                        .get(&group)
                        .map(|count| count.0);
                    assert!(wanted.is_none_or(|wanted| runners <= wanted));
                },
            );
        });
}

#[test]
fn a_fixed_fleet_never_gets_more_than_it_has_free_unless_it_queues() {
    check!()
        .with_type::<(RunnerPlacement, Option<MaxRunners>)>()
        .for_each(|(placement, cap)| {
            let Ok(placed) = placement.place_runners(*cap) else {
                return;
            };
            placement.slots.iter().enumerate().for_each(|(at, slot)| {
                let taken = placed
                    .runners
                    .iter()
                    .flatten()
                    .filter(|pool| pool.0 == at)
                    .count();
                let queued = placed.queued.contains(&PoolIndex(at));
                assert!(
                    slot.free.is_none_or(|free| taken <= usize::from(free.0))
                        || queued
                );
            });
        });
}

#[test]
fn a_cap_below_a_groups_classes_fails() {
    check!()
        .with_type::<(RunnerPlacement, MaxRunners)>()
        .for_each(|(placement, cap)| {
            let classes = placement.classes.iter().fold(
                BTreeMap::<&JobGroup, u16>::new(),
                |mut classes, class| {
                    let n = classes.entry(&class.group).or_default();
                    *n = n.saturating_add(1);
                    classes
                },
            );
            let over = classes.values().any(|count| *count > cap.as_count());
            let placed = placement.place_runners(Some(*cap));
            assert_eq!(
                matches!(placed, Err(PlanError::CapBelowClasses { .. })),
                over
            );
        });
}

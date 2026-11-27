//! Properties of placement.

use bolero::check;

use super::*;
use crate::examples::Nephew;
use crate::profile::Concurrency;
use crate::time::Seconds;

#[test]
fn every_class_gets_a_runner_and_none_more_than_its_units() {
    check!().with_type::<(Placement, Option<Max>)>().for_each(
        |(placement, cap)| {
            let Ok(placed) = placement.place(*cap) else {
                return;
            };
            for (class, RunnerCount(runners)) in
                placement.classes.iter().zip(placed.runners_per_class())
            {
                assert!(runners >= 1);
                assert!(usize::from(runners) <= class.units.len());
            }
        },
    );
}

#[test]
fn a_max_is_never_passed_and_a_group_never_passes_what_it_wanted() {
    check!().with_type::<(Placement, Option<Max>)>().for_each(
        |(placement, cap)| {
            let Ok(placed) = placement.place(*cap) else {
                return;
            };
            let limit = cap.map_or(256, |max| max.0);
            for (group, RunnerCount(runners)) in placed.runners_per_group() {
                assert!(runners <= limit);
                let wanted = placed.wanted().get(&group).map(|count| count.0);
                assert!(wanted.is_none_or(|wanted| runners <= wanted));
            }
        },
    );
}

#[test]
fn a_fixed_fleet_never_gets_more_than_it_has_free_unless_it_queues() {
    check!().with_type::<(Placement, Option<Max>)>().for_each(
        |(placement, cap)| {
            let Ok(placed) = placement.place(*cap) else {
                return;
            };
            for (at, slot) in placement.slots.iter().enumerate() {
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
            }
        },
    );
}

#[test]
fn a_cap_below_a_groups_classes_fails() {
    check!()
        .with_type::<(Placement, Max)>()
        .for_each(|(placement, cap)| {
            let mut classes: BTreeMap<&JobGroup, u16> = BTreeMap::new();
            for class in &placement.classes {
                classes
                    .entry(&class.group)
                    .and_modify(|n| *n = n.saturating_add(1))
                    .or_insert(1);
            }
            let over = classes.values().any(|count| *count > cap.0);
            let placed = placement.place(Some(*cap));
            assert_eq!(
                matches!(placed, Err(PlanError::CapBelowClasses { .. })),
                over
            );
        });
}

#[test]
fn free_fleet_runners_go_first_and_the_rest_overflow() {
    check!()
        .with_type::<(u16, FreeRunners, Option<Max>)>()
        .for_each(|(seconds, free, cap)| {
            let seconds = Seconds(u32::from(*seconds));
            let run = Nephew::run(seconds).with_trx_free(*free);
            let Ok(placed) = run.place(*cap) else { return };
            let total = placed.runners().0;
            let trx = placed.runners_on(&Nephew::trx()).0;
            let starsling = placed.runners_on(&Nephew::starsling()).0;
            assert_eq!(trx.saturating_add(starsling), total);
            assert_eq!(trx, total.min(free.0));
            let planned = GroupMilliseconds(seconds.0.saturating_mul(1000));
            let wanted =
                RunnerCount::wanted(planned, Concurrency(2), *cap).0.max(1);
            assert_eq!(total, wanted);
        });
}

#[test]
fn a_nephew_run_queues_on_trx_only_when_nothing_else_can_take_it() {
    check!()
        .with_type::<(u16, Option<Max>)>()
        .for_each(|(seconds, cap)| {
            let run = Nephew::run(Seconds(u32::from(*seconds)))
                .with_trx_free(FreeRunners(0));
            let Ok(placed) = run.place(*cap) else { return };
            assert!(!placed.queues_on(&Nephew::trx()));
            assert_eq!(placed.runners_on(&Nephew::trx()), RunnerCount(0));
        });
}

#[test]
fn the_matrix_limit_holds_and_the_plan_warns_when_it_bites() {
    check!().with_type::<u32>().for_each(|seconds| {
        let seconds = Seconds(*seconds % 200_000);
        let Ok(placed) =
            crate::examples::OverflowOnly::run(seconds).place(None)
        else {
            return;
        };
        let planned = GroupMilliseconds(seconds.0.saturating_mul(1000));
        let over = RunnerCount::exceeds_matrix(planned, Concurrency(2));
        assert_eq!(placed.warns_that_the_matrix_is_full(), over);
        assert!(placed.runners().0 <= 256);
    });
}

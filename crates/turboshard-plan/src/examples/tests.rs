//! Properties of the runs the examples share.

mod support;

use bolero::check;

use super::*;
use crate::max::{MATRIX_LIMIT, MaxRunners};
use crate::note::PlanNote;
use crate::profile::TaskConcurrency;
use support::formula_runners;

#[test]
fn free_fleet_runners_go_first_the_rest_overflow_and_nothing_queues() {
    check!()
        .with_type::<(u16, FreeRunners, Option<MaxRunners>)>()
        .for_each(|(tasks, free, cap)| {
            let tasks = TaskCount(u32::from(*tasks % 120));
            let request = PlanRequest {
                max: *cap,
                ..ExampleRuns::build_nephew_run(tasks, *free)
            };
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let trx = PoolName::from("trx");
            let on_trx = usize::from(plan.runners_on(&trx).0);
            let overflow = plan.runners_on(&PoolName::from("starsling")).0;
            let total = plan.shards.len();
            let wanted = formula_runners(
                tasks,
                ExampleRuns::TASK_SECONDS,
                TaskConcurrency::default(),
            );
            let ceiling = cap.unwrap_or(MATRIX_LIMIT).as_count();
            let wanted = usize::from(wanted.0.min(ceiling));
            assert_eq!(on_trx, total.min(usize::from(free.0)));
            assert_eq!(on_trx.saturating_add(usize::from(overflow)), total);
            assert_eq!(
                total,
                wanted.min(usize::try_from(tasks.0).unwrap_or(0))
            );
            assert!(!plan.queues_on(&trx));
        });
}

#[test]
fn the_matrix_limit_holds_and_the_plan_warns_when_it_bites() {
    check!()
        .with_generator(0..8u32)
        .exhaustive()
        .for_each(|hundreds| {
            let each = DurationSeconds(hundreds.saturating_mul(100));
            let mut request = ExampleRuns::overflow_only(TaskCount(300));
            request.weights.default_seconds = each;
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let wanted = formula_runners(
                TaskCount(300),
                each,
                TaskConcurrency::default(),
            );
            let warned = plan
                .notes
                .iter()
                .any(|note| matches!(note, PlanNote::MatrixFull { .. }));
            assert_eq!(warned, wanted.exceeds_matrix());
            assert_eq!(plan.shards.len(), usize::from(wanted.0.min(256)));
        });
}

#[test]
fn a_big_class_never_starves_a_small_one_and_extras_go_to_the_busier_class() {
    check!()
        .with_type::<(u8, u8, FreeRunners, FreeRunners)>()
        .for_each(|(big, small, box_free, trx_free)| {
            let big = TaskCount(u32::from(*big % 24));
            let small = TaskCount(u32::from(*small % 24));
            let free = (*box_free, *trx_free);
            let Ok(plan) =
                ExampleRuns::big_and_small(big, small, free).plan_shards()
            else {
                return;
            };
            let on = |pool: &str| plan.runners_on(&PoolName::from(pool)).0;
            assert_eq!(on("trx") > 0, small.0 > 0);
            assert_eq!(on("box") > 0, big.0 > 0);
            let classes = [
                (big.0, on("box"), box_free.0),
                (small.0, on("trx"), trx_free.0),
            ];
            let waiting = |(tasks, have, free): &(u32, u16, u16)| {
                have < free && u32::from(*have) < *tasks
            };
            classes.iter().zip(classes.iter().rev()).for_each(|(x, y)| {
                let busier = x.0.saturating_mul(u32::from(y.1));
                let lighter =
                    y.0.saturating_mul(u32::from(x.1.saturating_sub(1)));
                assert!(x.1 < 2 || !waiting(y) || busier >= lighter);
            });
        });
}

#[test]
fn the_wanted_runners_follow_the_pools_concurrency() {
    check!()
        .with_type::<(u8, TaskConcurrency, Option<MaxRunners>)>()
        .for_each(|(tasks, concurrency, cap)| {
            let tasks = TaskCount(u32::from(*tasks));
            let mut request = ExampleRuns::overflow_only(tasks);
            request.max = *cap;
            request
                .pools
                .iter_mut()
                .for_each(|pool| pool.shard.concurrency = *concurrency);
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let wanted =
                formula_runners(tasks, ExampleRuns::TASK_SECONDS, *concurrency);
            let ceiling = cap.unwrap_or(MATRIX_LIMIT).as_count();
            let wanted = usize::from(wanted.0.min(ceiling));
            let units = usize::try_from(tasks.0).unwrap_or(0);
            assert_eq!(plan.shards.len(), wanted.min(units));
        });
}

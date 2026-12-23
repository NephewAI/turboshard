//! Property tests for time factors and the wall target across a whole plan.

use std::num::NonZeroU8;
use std::time::Duration;

use bolero::check;

use super::helpers::{TASK_SECONDS, formula_runners};
use crate::duration::round_up_seconds;
use crate::request::plan::PlanRequest;
use crate::rules::task_ram::{RamNeed, TaskRam};
use crate::runners::fleet::FreeRunners;
use crate::runners::profile::{ShardProfile, TaskConcurrency, TimeFactor};
use crate::shards::count::ShardCount;
use crate::shards::plan::ReportCount;
use crate::shards::plan::ShardPlan;

/// Counts the tasks that the plan's shards on this pool run.
fn count_tasks_on(plan: &ShardPlan, pool: &str) -> usize {
    let shards = plan.shards.iter().filter(|s| s.entry.pool.0 == pool);
    shards.map(|shard| shard.entry.tasks.len()).sum()
}

/// Builds the nephew pools with `trx` free of charge.
fn build_free_trx_request(
    tasks: ReportCount,
    free: FreeRunners,
) -> PlanRequest {
    let mut request = PlanRequest::from_nephew_pools(tasks, free);
    request
        .pools
        .iter_mut()
        .filter(|pool| pool.name.0 == "trx")
        .for_each(|pool| pool.cost.0 = 0.0);
    request
}

#[test]
fn a_pools_time_factor_scales_its_shard_seconds_and_its_runner_count() {
    check!()
        .with_type::<(u8, TimeFactor)>()
        .for_each(|(tasks, factor)| {
            let tasks = ReportCount(u32::from(*tasks));
            let mut request = PlanRequest::from_unlimited_pool(tasks);
            request
                .pools
                .iter_mut()
                .for_each(|pool| pool.shard.time_factor = *factor);
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            plan.shards.iter().for_each(|shard| {
                let held = u32::try_from(shard.entry.tasks.len());
                let reference = TASK_SECONDS.saturating_mul(held.unwrap_or(0));
                let scaled = round_up_seconds(factor.scale_duration(reference));
                assert_eq!(shard.entry.seconds, scaled);
            });
            let profile = ShardProfile {
                time_factor: *factor,
                ..ShardProfile::default()
            };
            let wanted = formula_runners(tasks, TASK_SECONDS, profile);
            let units = usize::try_from(tasks.0).unwrap_or(0);
            let wanted = usize::from(wanted.0.min(256));
            assert_eq!(plan.shards.len(), wanted.min(units));
        });
}

#[test]
fn with_a_target_free_shards_finish_within_it_and_paid_shards_get_the_rest() {
    check!().with_type::<(u8, FreeRunners, u16)>().for_each(
        |(tasks, free, target)| {
            let tasks = ReportCount(u32::from(*tasks % 80));
            let wall = Duration::from_secs(u64::from(*target));
            let mut request = build_free_trx_request(tasks, *free);
            request.wall_target = Some(wall);
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let trx = plan.shards.iter().filter(|s| s.entry.pool.0 == "trx");
            let paid = plan.shards_on("starsling").0 > 0;
            trx.for_each(|shard| {
                let wait = shard.entry.seconds.checked_div(2);
                assert!(!paid || wait.is_some_and(|wait| wait <= wall));
            });
            let held: usize =
                plan.shards.iter().map(|s| s.entry.tasks.len()).sum();
            assert_eq!(held, usize::try_from(tasks.0).unwrap_or(0));
        },
    );
}

#[test]
fn a_target_that_free_runners_meet_leaves_the_paid_pool_nothing() {
    check!()
        .with_type::<(u8, FreeRunners)>()
        .for_each(|(tasks, free)| {
            let tasks = ReportCount(u32::from(*tasks % 80));
            let mut request = build_free_trx_request(tasks, *free);
            request.wall_target =
                Some(Duration::from_secs(u64::from(u16::MAX)));
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let paid = count_tasks_on(&plan, "starsling");
            assert_eq!(paid > 0, free.0 == 0 && tasks.0 > 0);
            assert!(plan.shards_on("trx").0 <= free.0);
        });
}

#[test]
fn without_a_target_a_free_pool_is_balanced_like_any_other() {
    check!()
        .with_type::<(u8, FreeRunners)>()
        .for_each(|(tasks, free)| {
            let tasks = ReportCount(u32::from(*tasks % 80));
            let paid = PlanRequest::from_nephew_pools(tasks, *free);
            let free_pool = build_free_trx_request(tasks, *free);
            let (Ok(paid), Ok(free_pool)) =
                (paid.plan_shards(), free_pool.plan_shards())
            else {
                return;
            };
            let shape = |plan: &ShardPlan| -> Vec<_> {
                plan.shards
                    .iter()
                    .map(|s| (s.entry.pool.clone(), s.entry.seconds))
                    .collect()
            };
            assert_eq!(shape(&paid), shape(&free_pool));
        });
}

#[test]
fn tasks_that_each_fill_a_runner_are_planned_one_at_a_time() {
    check!().with_type::<(u8, FreeRunners, u16)>().for_each(
        |(tasks, free, target)| {
            let tasks = ReportCount(u32::from(*tasks % 80));
            let mut filling = build_free_trx_request(tasks, *free);
            filling.wall_target = Some(Duration::from_secs((*target).into()));
            filling.shards = ShardCount::PerTask;
            let mut single = filling.clone();
            for pool in &mut single.pools {
                pool.shard.concurrency = TaskConcurrency::ONE;
            }
            filling.task_ram = Some(TaskRam {
                default: RamNeed(NonZeroU8::MAX),
                ..TaskRam::default()
            });
            let (Ok(filling), Ok(single)) =
                (filling.plan_shards(), single.plan_shards())
            else {
                return;
            };
            assert_eq!(
                count_tasks_on(&filling, "trx"),
                count_tasks_on(&single, "trx")
            );
        },
    );
}

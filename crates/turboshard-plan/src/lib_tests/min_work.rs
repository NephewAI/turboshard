//! Property tests for the least work that a runner gets.

use std::time::Duration;

use bolero::check;

use super::helpers::{TASK_SECONDS, capped_runners};
use crate::request::plan::PlanRequest;
use crate::runners::fleet::FreeRunners;
use crate::runners::max::MaxRunners;
use crate::runners::profile::TimeFactor;
use crate::shards::plan::ReportCount;

/// Gives the most runners that the work allows at this minimum, or `None` for
/// a minimum of zero.
fn work_cap(work: Duration, minimum: Duration) -> Option<usize> {
    let held = work.as_millis().checked_div(minimum.as_millis());
    held.map(|n| usize::try_from(n).unwrap_or(usize::MAX).max(1))
}

#[test]
fn the_shard_count_stays_within_the_scaled_work_over_the_minimum() {
    check!().with_type::<(u8, TimeFactor, u16)>().for_each(
        |(tasks, factor, minimum)| {
            let tasks = ReportCount(u32::from(*tasks));
            let mut request = PlanRequest::from_unlimited_pool(tasks);
            request
                .pools
                .iter_mut()
                .for_each(|pool| pool.shard.time_factor = *factor);
            request.min_shard_work = Duration::from_secs(u64::from(*minimum));
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let work = TASK_SECONDS.saturating_mul(tasks.0);
            let work = factor.scale_duration(work);
            let cap = work_cap(work, request.min_shard_work);
            let count = plan.shards.len();
            assert!(cap.is_none_or(|cap| count <= cap));
            assert_eq!(count > 0, tasks.0 > 0);
        },
    );
}

#[test]
fn a_minimum_of_nothing_or_a_second_plans_the_counts_it_always_did() {
    check!()
        .with_type::<(u8, bool)>()
        .for_each(|(tasks, one_second)| {
            let tasks = ReportCount(u32::from(*tasks));
            let base = PlanRequest::from_unlimited_pool(tasks);
            let mut limited = base.clone();
            limited.min_shard_work =
                Duration::from_secs(u64::from(*one_second));
            let (Ok(base), Ok(limited)) =
                (base.plan_shards(), limited.plan_shards())
            else {
                return;
            };
            assert_eq!(limited.shards.len(), base.shards.len());
        });
}

#[test]
fn the_shard_count_is_the_least_of_the_formula_the_max_and_the_work() {
    check!()
        .with_type::<(u8, FreeRunners, Option<MaxRunners>, u16)>()
        .for_each(|(tasks, free, cap, minimum)| {
            let tasks = ReportCount(u32::from(*tasks));
            let mut request = PlanRequest::from_nephew_pools(tasks, *free);
            request.max = *cap;
            request.min_shard_work = Duration::from_secs(u64::from(*minimum));
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let work = TASK_SECONDS.saturating_mul(tasks.0);
            let units = usize::try_from(tasks.0).unwrap_or(usize::MAX);
            let by_work = work_cap(work, request.min_shard_work);
            let wanted = capped_runners(tasks, *cap).min(units);
            let wanted = wanted.min(by_work.unwrap_or(usize::MAX));
            assert_eq!(plan.shards.len(), wanted);
        });
}

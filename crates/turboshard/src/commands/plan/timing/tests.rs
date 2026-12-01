//! Properties of timing a step.

use std::time::{Duration, Instant};

use bolero::check;

use super::{PlanTimings, TimedStep};
use turboshard_plan::DurationMillis;

/// Waits until `wait` has passed, without sleeping.
fn spin_for(wait: Duration) {
    let start = Instant::now();
    std::iter::repeat_with(Instant::now)
        .find(|now| now.duration_since(start) >= wait);
}

#[test]
fn a_step_takes_at_least_as_long_as_it_ran() {
    check!()
        .with_generator(1..8_u64)
        .exhaustive()
        .for_each(|millis| {
            let wait = Duration::from_millis(*millis);
            let now = TimedStep::run_sync_and_time(|| spin_for(wait));
            assert!(now.took.0 >= *millis, "{now:?}");
            let runtime = tokio::runtime::Builder::new_current_thread().build();
            let later = runtime.map(|rt| {
                rt.block_on(TimedStep::run_and_time(async { spin_for(wait) }))
            });
            assert!(later.is_ok_and(|later| later.took.0 >= *millis));
        });
}

#[test]
fn the_cache_and_plan_times_replace_only_their_own() {
    check!()
        .with_type::<(PlanTimings, DurationMillis, DurationMillis)>()
        .for_each(|(timings, cache, plan)| {
            let wanted = PlanTimings {
                cache: *cache,
                plan: *plan,
                ..*timings
            };
            let got = timings.with_query_and_plan_times(*cache, *plan);
            assert_eq!(got, wanted);
        });
}

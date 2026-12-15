//! Property tests for the cache types.

use bolero::check;

use crate::runners::pool::RunnerPool;

use super::*;

#[test]
fn a_set_flag_forces_the_run_and_a_clear_one_does_not() {
    check!().with_type::<bool>().exhaustive().for_each(|on| {
        assert_eq!(CacheForce::from(*on) == CacheForce::On, *on);
    });
}

#[test]
fn a_recorded_duration_divides_by_the_time_factor_of_the_pool_that_ran_it() {
    check!()
        .with_type::<(RecordedDuration, Vec<RunnerPool>)>()
        .for_each(|(record, pools)| {
            let ran_on = record.pool.as_ref();
            let pool =
                ran_on.and_then(|name| pools.iter().find(|p| p.name == *name));
            let want = pool.map_or(record.duration, |pool| {
                let divisor = f64::from(pool.shard.time_factor);
                Duration::from_secs_f64(record.duration.as_secs_f64() / divisor)
            });
            let got = record.normalize_for(pools);
            assert!(got.abs_diff(want) <= Duration::from_micros(1));
            let unknown = RecordedDuration {
                pool: None,
                ..record.clone()
            };
            assert_eq!(unknown.normalize_for(pools), record.duration);
        });
}

//! Property tests for the cache types.

use bolero::check;

use super::*;

#[test]
fn a_set_flag_forces_the_run_and_a_clear_one_does_not() {
    check!().with_type::<bool>().exhaustive().for_each(|on| {
        assert_eq!(CacheForce::from(*on) == CacheForce::On, *on);
    });
}

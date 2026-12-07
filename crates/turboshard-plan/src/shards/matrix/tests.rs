//! Property tests for the matrix flags.

use bolero::check;

use super::*;

#[test]
fn a_flag_is_on_exactly_when_its_bool_is_true() {
    check!().with_type::<bool>().exhaustive().for_each(|on| {
        let flag = CapFlag::from(*on);
        assert_eq!(flag == CapFlag::On, *on);
        assert_eq!(bool::from(flag), *on);
    });
}

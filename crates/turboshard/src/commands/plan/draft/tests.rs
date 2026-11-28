//! Properties of what a hit recorded.

use bolero::check;
use turboshard_plan::{DurationMillis, TaskHash};

use super::*;

#[test]
fn a_hit_records_a_duration_only_when_it_is_above_zero() {
    let cases = (0..3_u64, 0..3_u8);
    check!().with_generator(cases).for_each(|(millis, kind)| {
        let hash = TaskHash::from("held");
        let lookup = match kind {
            0 => Some(Lookup::Hit(DurationMillis(*millis))),
            1 => Some(Lookup::Miss),
            _ => None,
        };
        let answers = Answers(
            lookup
                .map(|each| (hash.clone(), each))
                .into_iter()
                .collect(),
        );
        let wanted =
            (*kind == 0 && *millis > 0).then_some(DurationMillis(*millis));
        assert_eq!(Draft::hit(&answers, &hash), wanted);
    });
}

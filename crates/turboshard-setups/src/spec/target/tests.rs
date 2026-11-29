//! Properties of the `uses` targets the checks refuse.

use bolero::{check, one_value_of};

use super::ActionTarget;

#[test]
fn a_uses_that_is_empty_or_leaves_its_repo_is_refused() {
    check!()
        .with_generator(one_value_of([
            "$/",
            "./",
            "$/../x",
            "o/r/../x@v1",
            "o/r@",
        ]))
        .exhaustive()
        .for_each(|text| assert!(text.parse::<ActionTarget>().is_err()));
}

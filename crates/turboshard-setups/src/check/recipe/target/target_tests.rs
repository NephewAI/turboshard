//! This module holds the properties of the `uses` targets that the checks
//! refuse.

use bolero::{check, one_value_of};
use github_actions_models::common::Uses;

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
            "/r@v1",
            "o/@v1",
            "docker://alpine",
        ]))
        .exhaustive()
        .for_each(|text| {
            let uses = Uses::parse(*text).ok();
            assert!(uses.is_some_and(|uses| {
                ActionTarget::try_from(&uses).is_err()
            }));
        });
}

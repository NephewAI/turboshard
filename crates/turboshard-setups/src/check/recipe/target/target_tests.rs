//! This module holds the properties of the `uses` targets that the checks
//! refuse or read like the runner.

use bolero::{check, one_value_of};
use github_actions_models::common::Uses;

use super::ActionTarget;

#[test]
fn a_remote_uses_that_leaves_its_repo_or_is_incomplete_is_refused() {
    check!()
        .with_generator(one_value_of([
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

#[test]
fn a_local_uses_is_read_as_the_runner_reads_it() {
    let cases = [
        ("./", ""),
        ("$/", ""),
        ("./.github/actions/x", ".github/actions/x"),
        ("./x/", "x"),
        ("./../x", "../x"),
        ("$/../x", "../x"),
    ];
    for (text, path) in cases {
        let uses = Uses::parse(text).unwrap();
        assert_eq!(
            ActionTarget::try_from(&uses).ok(),
            Some(ActionTarget::Local(path.to_owned())),
            "{text}"
        );
    }
}

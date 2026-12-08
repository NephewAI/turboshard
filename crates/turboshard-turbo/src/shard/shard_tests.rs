//! Running a shard: the capabilities that its gates ask for.

use std::collections::BTreeSet;
use std::sync::Arc;

use rstest::rstest;
use turboshard_plan::{CapFlag, CapName};

use crate::lib_tests::helpers::{
    GitClone, PASSING, PackageSpec, RecordingSetups, SCRIPTLESS,
    WrittenWorkspace, build_chain, run_quietly,
};

const FIRST: &[&str] = &["needs:first"];
const SECOND: &[&str] = &["needs:second"];

#[rstest]
#[case::no_tags(vec![PASSING], &[])]
#[case::a_tag_that_asks_for_nothing(vec![PASSING.with_tags(&["plain"])], &[])]
#[case::one_need(vec![PASSING.with_tags(FIRST)], &["first"])]
#[case::two_needs_of_one_package(
    vec![PASSING.with_tags(&["needs:first", "needs:second", "plain"])],
    &["first second"]
)]
#[case::a_dependent_inherits_the_need(
    vec![PASSING.with_tags(FIRST), PASSING.with_dependencies(&[0])],
    &["first"]
)]
#[case::a_dependent_adds_its_own_need(
    vec![
        PASSING.with_tags(FIRST),
        PASSING.with_tags(SECOND).with_dependencies(&[0]),
    ],
    &["first", "first second"]
)]
#[case::needs_pass_down_a_chain(
    vec![
        PASSING.with_tags(FIRST),
        PASSING.with_tags(&["plain"]).with_dependencies(&[0]),
        PASSING.with_tags(SECOND).with_dependencies(&[1]),
    ],
    &["first", "first second"]
)]
#[case::a_package_waits_for_the_needs_of_all_dependencies(
    vec![
        PASSING.with_tags(FIRST),
        PASSING.with_tags(SECOND),
        PASSING.with_dependencies(&[0, 1]),
    ],
    &["first", "second", "first second"]
)]
#[case::a_dependency_without_scripts_still_asks(
    vec![SCRIPTLESS.with_tags(FIRST), PASSING.with_dependencies(&[0])],
    &["first"]
)]
#[case::an_untagged_chain(build_chain(), &[])]
#[tokio::test(flavor = "multi_thread")]
async fn each_task_waits_for_its_own_and_its_prerequisites_needs(
    #[case] packages: Vec<PackageSpec>,
    #[case] gates: &[&str],
) {
    let written = WrittenWorkspace::write_packages(&packages);
    let (_, mut entry) = written.plan_all_tasks().await;
    entry.needs = ["first", "second"]
        .iter()
        .map(|cap| (CapName::from(*cap), CapFlag::On))
        .collect();
    let recording = Arc::new(RecordingSetups::default());
    let clone = GitClone::clone_repository(&written.root_dir());
    let options = written.shard_options();
    run_quietly(clone.turbo_root(), &entry, recording.clone(), options)
        .await
        .unwrap();
    let expected: BTreeSet<BTreeSet<CapName>> = gates
        .iter()
        .map(|caps| caps.split_whitespace().map(CapName::from).collect())
        .collect();
    assert_eq!(recording.collect_asked_needs(), expected);
}

//! The tasks that each task of a loaded graph waits for.

use std::collections::BTreeSet;

use rstest::rstest;

use crate::lib_tests::helpers::{
    PASSING, PackageSpec, SCRIPTLESS, WrittenWorkspace, build_chain,
    build_fan_in,
};

/// One task waiting for another, as package index, task, package index and
/// task.
type Edge = (usize, &'static str, usize, &'static str);

/// One task waiting for another, by package name and task name.
type NamedEdge = (String, String, String, String);

#[rstest]
#[case::single(vec![PASSING], &[(0, "test", 0, "build")])]
#[case::unrelated_packages(
    vec![PASSING, PASSING],
    &[(0, "test", 0, "build"), (1, "test", 1, "build")]
)]
#[case::chain(
    build_chain(),
    &[
        (0, "test", 0, "build"),
        (1, "test", 1, "build"),
        (2, "test", 2, "build"),
        (1, "build", 0, "build"),
        (2, "build", 1, "build"),
    ]
)]
#[case::fan_in(
    build_fan_in(),
    &[
        (0, "test", 0, "build"),
        (1, "test", 1, "build"),
        (2, "test", 2, "build"),
        (2, "build", 0, "build"),
        (2, "build", 1, "build"),
    ]
)]
#[case::a_dependency_without_scripts(
    vec![SCRIPTLESS, PASSING.with_dependencies(&[0])],
    &[
        (0, "test", 0, "build"),
        (1, "test", 1, "build"),
        (1, "build", 0, "build"),
    ]
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_task_waits_for_its_own_build_and_its_dependencies_builds(
    #[case] packages: Vec<PackageSpec>,
    #[case] waits: &[Edge],
) {
    let written = WrittenWorkspace::write_packages(&packages);
    let loaded = written.load_shared_graph().await;
    let tasks = &loaded.graph.tasks;
    let found: BTreeSet<NamedEdge> = tasks
        .iter()
        .flat_map(|(key, task)| {
            let waited = task.deps.iter().filter_map(|dep| tasks.get(dep.0));
            waited.map(move |(dep, _)| {
                (
                    key.package.to_string(),
                    key.task.to_string(),
                    dep.package.to_string(),
                    dep.task.to_string(),
                )
            })
        })
        .collect();
    let expected = waits
        .iter()
        .map(|(at, task, dep, dep_task)| {
            (
                written.name_package(*at),
                (*task).to_owned(),
                written.name_package(*dep),
                (*dep_task).to_owned(),
            )
        })
        .collect();
    assert_eq!(found, expected);
}

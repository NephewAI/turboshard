//! The affected scope of a loaded graph against an uncommitted edit.

use std::collections::BTreeSet;

use rstest::rstest;
use turboshard_plan::AffectedScope;

use crate::graph::{GraphWalk, TaskGraph};
use crate::lib_tests::helpers::{
    EditPlace, PASSING, PackageSpec, SCRIPTLESS, WrittenWorkspace, build_chain,
    build_fan_in,
};

#[rstest]
#[case::lone_package(vec![PASSING], 0, EditPlace::Input, &[0])]
#[case::file_no_task_lists(vec![PASSING], 0, EditPlace::Outside, &[0])]
#[case::chain_root(build_chain(), 0, EditPlace::Input, &[0, 1, 2])]
#[case::chain_middle(build_chain(), 1, EditPlace::Input, &[1, 2])]
#[case::chain_leaf(build_chain(), 2, EditPlace::Input, &[2])]
#[case::fan_in_first(build_fan_in(), 0, EditPlace::Input, &[0, 2])]
#[case::fan_in_second(build_fan_in(), 1, EditPlace::Input, &[1, 2])]
#[case::unrelated_packages(vec![PASSING, PASSING], 1, EditPlace::Input, &[1])]
#[case::a_package_without_scripts_is_affected_with_its_dependents(
    vec![SCRIPTLESS, PASSING.with_dependencies(&[0])],
    0,
    EditPlace::Input,
    &[0, 1]
)]
#[tokio::test(flavor = "multi_thread")]
async fn an_edit_affects_exactly_its_package_and_the_packages_depending_on_it(
    #[case] packages: Vec<PackageSpec>,
    #[case] edited: usize,
    #[case] place: EditPlace,
    #[case] affected: &[usize],
) {
    let written = WrittenWorkspace::write_packages(&packages);
    place.edit_package(&written.root_dir(), edited);
    let mut options = written.load_options(GraphWalk::Shared);
    options.affected_base = Some(String::from("HEAD"));
    let loaded = TaskGraph::load_graph(written.turbo_root(), options)
        .await
        .unwrap();
    let packages_in = |scope: AffectedScope| -> BTreeSet<String> {
        let tasks = loaded.graph.tasks.iter();
        let in_scope = tasks.filter(|(_, task)| task.scope == scope);
        in_scope.map(|(key, _)| key.package.to_string()).collect()
    };
    let expected: BTreeSet<String> = affected
        .iter()
        .map(|at| written.name_package(*at))
        .collect();
    assert_eq!(packages_in(AffectedScope::Affected), expected);
    assert!(packages_in(AffectedScope::Unaffected).is_disjoint(&expected));
}

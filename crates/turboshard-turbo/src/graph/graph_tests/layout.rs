//! The workspace layout that a loaded graph reads: package directories,
//! workspace dependencies and the files that tasks read outside their packages.

use rstest::rstest;

use crate::lib_tests::helpers::{
    PackageSpec, WrittenWorkspace, build_chain, build_fan_in,
};

/// A `turbo.json` whose `build` takes `inputs` and `test` takes none.
fn write_turbo_json(inputs: &str) -> String {
    format!(
        r#"{{"tasks":{{
  "build":{{"inputs":[{inputs}],"dependsOn":["^build"]}},
  "test":{{"dependsOn":["build"]}}
}}}}"#
    )
}

#[rstest]
#[case::chain_and_a_root_input(
    build_chain(),
    r#""src/**","$TURBO_ROOT$/shared/**""#,
    vec![vec![], vec![0], vec![1]],
    &["/shared/"]
)]
#[case::fan_in_and_two_outside_inputs(
    build_fan_in(),
    r#""src/**","../../config/tsconfig.json","$TURBO_ROOT$/libs/*/index.ts""#,
    vec![vec![], vec![], vec![0, 1]],
    &["/config/tsconfig.json", "/libs/"]
)]
#[case::only_inputs_inside_the_package(
    build_chain(),
    r#""src/**","package.json""#,
    vec![vec![], vec![0], vec![1]],
    &[]
)]
#[tokio::test(flavor = "multi_thread")]
async fn the_loaded_graph_places_packages_and_their_outside_inputs(
    #[case] packages: Vec<PackageSpec>,
    #[case] inputs: &str,
    #[case] deps: Vec<Vec<usize>>,
    #[case] reads: &[&str],
) {
    let written = WrittenWorkspace::write_packages_with(
        &packages,
        &write_turbo_json(inputs),
    );
    let loaded = written.load_shared_graph().await;
    let layout = &loaded.packages;
    for (at, wanted) in deps.iter().enumerate() {
        let name = written.name_package(at).as_str().into();
        assert_eq!(
            layout.dirs.get(&name).map(String::as_str),
            Some(format!("packages/p{at}").as_str())
        );
        let found: Vec<String> = layout
            .deps
            .get(&name)
            .into_iter()
            .flatten()
            .map(ToString::to_string)
            .collect();
        let wanted: Vec<String> = wanted
            .iter()
            .map(|dep| written.name_package(*dep))
            .collect();
        assert_eq!(found, wanted);
        let build = layout.reads.get(&written.key_task(at, "build"));
        let patterns: Vec<&str> = build
            .into_iter()
            .flatten()
            .map(turboshard_plan::SparsePattern::as_str)
            .collect();
        assert_eq!(patterns, reads);
        assert!(!layout.reads.contains_key(&written.key_task(at, "test")));
    }
}

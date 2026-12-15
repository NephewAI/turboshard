//! Scenarios that load a sparse clone and check that its task hashes equal a
//! full clone's.

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::sync::Arc;

use rstest::rstest;
use turboshard_plan::{MatrixEntry, PackageShare, SparseCheckout, TaskKey};

use super::helpers::{
    GitClone, NoSetups, PASSING, PackageSpec, SCRIPTLESS, WrittenWorkspace,
    build_chain, build_fan_in, commit_all, run_quietly,
};
use crate::graph::{GraphWalk, TaskGraph};
use crate::shard::ShardExit;

/// The paths that every sparse clone keeps: what turbo reads from disk.
const KEPT: [&str; 6] = [
    "/package.json",
    "/**/package.json",
    "/turbo.json",
    "/**/turbo.json",
    "/pnpm-workspace.yaml",
    "/pnpm-lock.yaml",
];

/// A `turbo.json` whose tasks take `inputs`, a `"inputs": [...],` field or
/// nothing.
fn write_turbo_json(inputs: &str) -> String {
    format!(
        r#"{{"tasks":{{
  "build":{{{inputs}"outputs":["out/**"]}},
  "test":{{{inputs}"dependsOn":["build"]}}
}}}}"#
    )
}

/// Writes `text` at `relative` below `root`, making directories as needed.
fn write_file(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[rstest]
#[case::glob_matching_only_absent_files(
    r#""inputs":["docs/**","package.json"],"#,
    &[],
    &[]
)]
#[case::default_inputs(
    "",
    &[],
    &[]
)]
#[case::literal_directory(
    r#""inputs":["docs","package.json"],"#,
    &[],
    &[]
)]
#[case::literal_file_outside_the_package(
    r#""inputs":["$TURBO_ROOT$/shared/x.txt","package.json"],"#,
    &[],
    &[]
)]
#[case::exclusion_of_an_absent_file(
    r#""inputs":["docs/**","!docs/b.md","package.json"],"#,
    &[],
    &[]
)]
#[case::symlink_the_clone_keeps_beside_absent_files(
    r#""inputs":["docs/**","$TURBO_ROOT$/shared/link.txt","package.json"],"#,
    &[("shared/link.txt", "x.txt")],
    &["/shared/link.txt", "/shared/x.txt"]
)]
#[case::input_files_the_clone_keeps(
    r#""inputs":["docs/**","src/**","package.json"],"#,
    &[],
    &["/packages/p0/docs/a.md"]
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_sparse_clone_hashes_like_a_full_one(
    #[case] inputs: &str,
    #[case] links: &[(&str, &str)],
    #[case] kept_extra: &[&str],
) {
    let written = WrittenWorkspace::write_packages_with(
        &[PASSING],
        &write_turbo_json(inputs),
    );
    let root = written.root_dir();
    write_file(&root, "packages/p0/docs/a.md", "a\n");
    write_file(&root, "packages/p0/docs/b.md", "b\n");
    write_file(&root, "shared/x.txt", "x\n");
    for (link, target) in links {
        let link = root.join(link);
        symlink(target, link).unwrap();
    }
    commit_all(&root);
    let patterns: Vec<&str> = KEPT.iter().chain(kept_extra).copied().collect();
    let full = GitClone::clone_repository(&root);
    let sparse = GitClone::clone_sparse(&root, &patterns);
    for clone in [&full, &sparse] {
        write_file(&clone.root_path(), "packages/p0/docs/untracked.md", "u\n");
    }
    assert!(
        !sparse
            .root_path()
            .join("packages/p0/src/index.txt")
            .exists()
    );
    let (full_root, sparse_root) = (full.root_path(), sparse.root_path());
    let full = written.load_graph(&full_root, GraphWalk::Shared).await;
    let sparse = written.load_graph(&sparse_root, GraphWalk::Shared).await;
    let (full, sparse) = (full.unwrap(), sparse.unwrap());
    assert!(full.graph.task_hashes().count() > 0);
    assert_eq!(sparse.graph, full.graph);
}

/// Tells whether the clone lacks the source of one of the first `count`
/// packages.
fn lacks_a_package(clone: &GitClone, count: usize) -> bool {
    (0..count).any(|at| {
        let source = format!("packages/p{at}/src");
        !clone.root_path().join(source).exists()
    })
}

/// The tasks of an entry and every task they wait for, as the planner reads
/// them for a shard's checkout.
fn collect_read_tasks<'a>(
    graph: &'a TaskGraph,
    entry: &'a MatrixEntry,
) -> BTreeSet<&'a TaskKey> {
    let mut seen = BTreeSet::new();
    let mut work: Vec<&TaskKey> = entry.tasks.iter().map(|t| &t.id).collect();
    while let Some(id) = work.pop() {
        if seen.insert(id) {
            let task = graph.tasks.find_task(id);
            let waited = task.into_iter().flat_map(|task| &task.deps);
            let keys = waited.filter_map(|dep| graph.tasks.get(dep.0));
            work.extend(keys.map(|(key, _)| key));
        }
    }
    seen
}

#[rstest]
#[case::chain_with_a_root_input(
    build_chain(),
    r#""src/**","package.json","$TURBO_ROOT$/shared/**""#
)]
#[case::fan_in_with_a_file_outside(
    build_fan_in(),
    r#""src/**","package.json","$TURBO_ROOT$/shared/x.txt""#
)]
#[case::scriptless_dependency_and_a_separate_package(
    vec![SCRIPTLESS, PASSING.with_dependencies(&[0]), PASSING],
    r#""src/**","package.json""#
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_shard_in_a_sparse_clone_of_its_set_hashes_as_the_plan_did(
    #[case] packages: Vec<PackageSpec>,
    #[case] inputs: &str,
) {
    let turbo_json = format!(
        r#"{{"tasks":{{
  "build":{{"inputs":[{inputs}],"dependsOn":["^build"],"outputs":["out/**"]}},
  "test":{{"inputs":[{inputs}],"dependsOn":["build"]}}
}}}}"#
    );
    let written = WrittenWorkspace::write_packages_with(&packages, &turbo_json);
    let root = written.root_dir();
    write_file(&root, "shared/x.txt", "x\n");
    write_file(&root, "shared/other.txt", "other\n");
    commit_all(&root);
    let loaded = written.load_shared_graph().await;
    let kept: Vec<_> =
        KEPT.map(|each| each.to_owned().try_into().unwrap()).into();
    let rules = SparseCheckout {
        base: kept,
        max_share: PackageShare::try_from(100).unwrap(),
        ..SparseCheckout::default()
    };
    let mut narrower = 0;
    for entry in &written.plan_package_entries(&loaded.graph) {
        let tasks = collect_read_tasks(&loaded.graph, entry);
        let set = rules.list_patterns(&loaded.packages, &tasks).unwrap();
        let lines: Vec<&str> = set.iter().map(String::as_str).collect();
        let clone = GitClone::clone_sparse(&root, &lines);
        let left_off = lacks_a_package(&clone, packages.len());
        narrower = usize::saturating_add(narrower, usize::from(left_off));
        let setups = Arc::new(NoSetups);
        let options = written.shard_options();
        let ran = run_quietly(clone.turbo_root(), entry, setups, options)
            .await
            .unwrap();
        assert_eq!(ran.exit, ShardExit::Passed, "{set:?} {ran:?}");
        assert!(ran.mismatch.is_none(), "{ran:?}");
    }
    assert!(narrower > 0);
}

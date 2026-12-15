//! Scenarios that load a sparse clone and check that its task hashes equal a
//! full clone's.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use rstest::rstest;

use super::helpers::{GitClone, PASSING, WrittenWorkspace, commit_all};
use crate::graph::GraphWalk;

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

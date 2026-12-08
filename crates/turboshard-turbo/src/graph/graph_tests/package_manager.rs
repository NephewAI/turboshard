//! The package manager check against a workspace that has no package manager.

use crate::graph::{GraphWalk, PackageManagerCheck, TaskGraph};
use crate::lib_tests::helpers::{PASSING, WrittenWorkspace};

#[tokio::test(flavor = "multi_thread")]
async fn only_a_skipped_check_loads_a_workspace_without_a_package_manager() {
    let written = WrittenWorkspace::write_packages(&[PASSING]);
    let manifest = r#"{"name":"root","private":true}"#;
    let manifest_path = written.root_dir().join("package.json");
    tokio::fs::write(manifest_path, manifest).await.unwrap();
    let load = |check: PackageManagerCheck| {
        let mut options = written.load_options(GraphWalk::Shared);
        options.package_manager = check;
        TaskGraph::load_graph(written.turbo_root(), options)
    };
    let required = load(PackageManagerCheck::Required).await;
    let skipped = load(PackageManagerCheck::Skipped).await;
    assert!(required.is_err(), "{required:?}");
    assert!(skipped.is_ok(), "{skipped:?}");
}

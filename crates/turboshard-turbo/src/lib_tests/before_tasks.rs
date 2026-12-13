//! Scenarios of shards whose `before-tasks` setups put the package manager on
//! `PATH` before turbo starts.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;

use rstest::rstest;
use turboshard_plan::CapName;

use super::helpers::{
    GitClone, PASSING, ScriptedSetups, WrittenWorkspace, run_quietly,
};
use crate::scheduler::{CapabilitySetupError, SetupExports};
use crate::shard::{ShardExit, ShardOptions};

/// Writes a `pnpm` into a new directory that records its arguments in
/// `marker`, and returns the directory.
fn write_fake_package_manager(marker: &Path) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("pnpm");
    let text = format!("#!/bin/sh\necho \"$@\" >> {}\n", marker.display());
    std::fs::write(&script, text).unwrap();
    let executable = std::fs::Permissions::from_mode(0o755);
    std::fs::set_permissions(&script, executable).unwrap();
    dir
}

#[rstest]
#[case::listed_and_ready(
    true,
    true,
    Some("run build\nrun test"),
    ShardExit::Passed
)]
#[case::ready_but_not_listed(false, true, None, ShardExit::Passed)]
#[case::listed_and_failed(true, false, None, ShardExit::TaskFailed)]
#[tokio::test(flavor = "multi_thread")]
async fn turbo_finds_the_package_manager_that_a_before_tasks_setup_put_on_path(
    #[case] listed: bool,
    #[case] ready: bool,
    #[case] recorded: Option<&str>,
    #[case] exit: ShardExit,
) {
    let written = WrittenWorkspace::write_packages(&[PASSING]);
    let (_, entry) = written.plan_all_tasks().await;
    let scratch = tempfile::tempdir().unwrap();
    let marker = scratch.path().join("marker");
    let fake = write_fake_package_manager(&marker);
    let setup = CapName::from("node");
    let ended = if ready {
        Ok(SetupExports {
            path: vec![fake.path().to_path_buf()],
            ..SetupExports::default()
        })
    } else {
        Err(CapabilitySetupError {
            capability: setup.clone(),
            reason: String::from("no network"),
        })
    };
    let options = ShardOptions {
        before_tasks: listed.then_some(setup).into_iter().collect(),
        ..written.shard_options()
    };
    let clone = GitClone::clone_repository(&written.root_dir());
    let setups = Arc::new(ScriptedSetups(ended));
    let ran = run_quietly(clone.turbo_root(), &entry, setups, options)
        .await
        .unwrap();
    let wrote = tokio::fs::read_to_string(&marker).await.ok();
    assert_eq!(wrote.as_deref().map(str::trim), recorded);
    assert_eq!(ran.exit, exit, "{ran:?}");
    assert!(ran.failed.is_empty());
}

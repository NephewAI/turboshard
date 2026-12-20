//! Scenarios where a shard's hashes differ from the plan's, and what the
//! mismatch names as the cause.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use rstest::rstest;
use turboshard_plan::{MatrixEntry, ShortHash, TaskHashParts};

use super::helpers::{
    GitClone, NoSetups, PASSING, PackageSpec, WrittenWorkspace,
    build_hashed_entry, run_quietly,
};
use crate::shard::ShardOutcome;

/// A `turbo.json` whose `build` task hashes the value of `SEED`, which no
/// side sets unless a case does.
const HASHES_SEED: &str = r#"{
  "tasks": {
    "build": {
      "env": ["SEED"],
      "inputs": ["src/**", "package.json"],
      "outputs": ["out/**"]
    },
    "test": { "inputs": ["src/**", "package.json"] }
  }
}
"#;

/// A `turbo.json` like the shared one, but whose `build` task has one more
/// output.
const MORE_OUTPUTS: &str = r#"{
  "tasks": {
    "build": {
      "dependsOn": ["^build"],
      "inputs": ["src/**", "package.json"],
      "outputs": ["out/**", "more/**"]
    },
    "test": {
      "dependsOn": ["build"],
      "inputs": ["src/**", "package.json"],
      "outputs": ["out/**"]
    }
  }
}
"#;

/// Changes the clone of the workspace at the given root, without committing.
type Edit = fn(&Path);

/// Changes the plan's entry before the shard runs it.
type Tamper = fn(&mut MatrixEntry);

/// Writes a line into a file of package `p0` in the clone.
fn write_p0(root: &Path, file: &str) {
    fs::write(root.join("packages/p0").join(file), "x\n").unwrap();
}

/// Removes a file of package `p0` from the clone.
fn remove_p0(root: &Path, file: &str) {
    fs::remove_file(root.join("packages/p0").join(file)).unwrap();
}

/// Returns the parts that the plan holds for the entry's first task.
fn parts_of(entry: &mut MatrixEntry) -> &mut TaskHashParts {
    entry.tasks[0].parts.as_mut().unwrap()
}

/// Returns the lines of the mismatch error below its first two, with the
/// case's package names replaced by `p0`, `p1` and so on.
fn read_cause_lines(
    written: &WrittenWorkspace,
    ran: &ShardOutcome,
) -> Vec<String> {
    let text = ran.mismatch_error().expect("a hash mismatch").to_string();
    let named = (0..4).fold(text, |text, at| {
        text.replace(&written.name_package(at), &format!("p{at}"))
    });
    named.lines().skip(2).map(str::to_owned).collect()
}

/// Asserts that each line starts with the text that the case expects.
fn assert_lines_start_with(lines: &[String], expected: &[&str]) {
    assert_eq!(lines.len(), expected.len(), "{lines:#?}");
    for (line, start) in lines.iter().zip(expected) {
        assert!(line.trim_start().starts_with(start), "{line}");
    }
}

#[rstest]
#[case::a_changed_file(
    vec![PASSING],
    &[(0, "build"), (0, "test")],
    |root: &Path| write_p0(root, "src/index.txt"),
    (0, "build"),
    &["input files differ:", "changed  packages/p0/src/index.txt"]
)]
#[case::a_file_the_commit_does_not_have(
    vec![PASSING],
    &[(0, "build"), (0, "test")],
    |root: &Path| write_p0(root, "src/new.txt"),
    (0, "build"),
    &["input files differ:", "extra    packages/p0/src/new.txt"]
)]
#[case::a_file_the_commit_has_that_the_disk_lost(
    vec![PASSING],
    &[(0, "build"), (0, "test")],
    |root: &Path| remove_p0(root, "src/index.txt"),
    (0, "build"),
    &["input files differ:", "missing  packages/p0/src/index.txt"]
)]
#[case::the_dependency_is_the_root_when_both_run_here(
    vec![PASSING, PASSING.with_dependencies(&[0])],
    &[(0, "build"), (1, "build")],
    |root: &Path| write_p0(root, "src/index.txt"),
    (0, "build"),
    &["input files differ:", "changed  packages/p0/src/index.txt"]
)]
#[case::a_dependency_that_runs_elsewhere_is_named(
    vec![PASSING, PASSING.with_dependencies(&[0])],
    &[(1, "build")],
    |root: &Path| write_p0(root, "src/index.txt"),
    (1, "build"),
    &["dependency task hashes differ", "p0#build"]
)]
#[case::a_turbo_json_edit_changes_the_definition(
    vec![PASSING],
    &[(0, "build")],
    |root: &Path| fs::write(root.join("turbo.json"), MORE_OUTPUTS).unwrap(),
    (0, "build"),
    &["resolved task definition differs:", "this shard resolved:"]
)]
#[tokio::test(flavor = "multi_thread")]
async fn an_edit_to_the_shards_checkout_is_named_as_the_cause(
    #[case] packages: Vec<PackageSpec>,
    #[case] listed: &[(usize, &str)],
    #[case] edit: Edit,
    #[case] root: (usize, &str),
    #[case] expected: &[&str],
) {
    let written = WrittenWorkspace::write_packages(&packages);
    let loaded = written.load_shared_graph().await;
    let tasks: Vec<_> = listed
        .iter()
        .map(|(at, task)| written.key_task(*at, task))
        .collect();
    let entry = build_hashed_entry(&loaded.graph, &tasks, 1);
    let clone = GitClone::clone_repository(&written.root_dir());
    edit(&clone.root_path());
    let setups = Arc::new(NoSetups);
    let options = written.shard_options();
    let ran = run_quietly(clone.turbo_root(), &entry, setups, options)
        .await
        .unwrap();
    let mismatch = ran.mismatch.as_ref().expect("a hash mismatch");
    assert_eq!(mismatch.task, written.key_task(root.0, root.1));
    assert_lines_start_with(&read_cause_lines(&written, &ran), expected);
}

#[rstest]
#[case::a_changed_global_hash(
    |entry: &mut MatrixEntry| {
        parts_of(entry).global = ShortHash::from("0");
    },
    None,
    &["global hash differs:"]
)]
#[case::a_changed_external_dependencies_hash(
    |entry: &mut MatrixEntry| {
        parts_of(entry).external = None;
    },
    None,
    &["external dependencies hash differs:"]
)]
#[case::a_changed_definition(
    |entry: &mut MatrixEntry| {
        parts_of(entry).definition = ShortHash::from("0");
    },
    None,
    &["resolved task definition differs:", "this shard resolved:"]
)]
#[case::a_changed_env_value(
    |entry: &mut MatrixEntry| {
        let env = &mut parts_of(entry).env;
        env.insert("SEED".into(), ShortHash::from("0"));
    },
    Some("1"),
    &["hashed env vars differ:", "SEED  value differs"]
)]
#[case::an_env_var_the_plan_job_did_not_have(
    |entry: &mut MatrixEntry| {
        parts_of(entry).env.clear();
    },
    Some("1"),
    &["hashed env vars differ:", "SEED  set in this shard only"]
)]
#[case::an_env_var_only_the_plan_job_had(
    |entry: &mut MatrixEntry| {
        let env = &mut parts_of(entry).env;
        env.insert("SEED".into(), ShortHash::from("0"));
    },
    None,
    &["hashed env vars differ:", "SEED  set in the plan job only"]
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_component_that_the_plan_job_hashed_differently_is_named(
    #[case] tamper: Tamper,
    #[case] seed: Option<&str>,
    #[case] expected: &[&str],
) {
    let packages = [PASSING];
    let written = WrittenWorkspace::write_packages_with(&packages, HASHES_SEED);
    let loaded = written.load_shared_graph().await;
    let tasks = [written.key_task(0, "build")];
    let mut entry = build_hashed_entry(&loaded.graph, &tasks, 1);
    tamper(&mut entry);
    let planned = entry.tasks[0].hash.take();
    entry.tasks[0].hash = planned.map(|hash| format!("{hash}0").into());
    let clone = GitClone::clone_repository(&written.root_dir());
    let setups = Arc::new(NoSetups);
    let mut options = written.shard_options();
    if let Some(value) = seed {
        options.environment.insert("SEED".into(), value.into());
    }
    let ran = run_quietly(clone.turbo_root(), &entry, setups, options)
        .await
        .unwrap();
    assert_lines_start_with(&read_cause_lines(&written, &ran), expected);
}

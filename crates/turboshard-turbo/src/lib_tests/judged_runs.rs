//! A shard's trace of a real task, judged against a later commit.

use std::collections::BTreeSet;
use std::sync::Arc;

use rstest::rstest;
use turboshard_plan::{EnvVar, RunAttempt, RunId, ShardName};

use super::helpers::{
    GitClone, NoSetups, PASSING, WrittenWorkspace, build_timed_entry,
    commit_all, run_quietly,
};
use crate::graph::GraphWalk;
use crate::shard::ShardOptions;
use crate::trace::{
    GitHead, RecordedTrace, ShardTracing, StoredBundle, StoredTrace, TestShim,
    Trace, TraceFinder, TraceFindings, TraceJudging, TraceSettings,
};

const TURBO_JSON: &str = r#"{
  "globalDependencies": [".node-version"],
  "tasks": {
    "build": { "outputs": ["dist/**"] },
    "test": {
      "outputs": ["coverage/**"],
      "inputs": ["src/**", "package.json", "run.sh"],
      "env": ["MODE"]
    }
  }
}
"#;

/// Writes a workspace whose `test` task runs `script`, and commits it.
fn write_tool_workspace(script: &str) -> WrittenWorkspace {
    let written = WrittenWorkspace::write_packages_with(&[PASSING], TURBO_JSON);
    let package = written.root_dir().join("packages/p0");
    let manifest = format!(
        r#"{{"name":"{}","version":"1.0.0","scripts":{{"test":"sh run.sh"}}}}"#,
        written.name_package(0),
    );
    std::fs::write(package.join("package.json"), manifest).unwrap();
    std::fs::write(package.join("run.sh"), script).unwrap();
    std::fs::write(package.join("src/a.ts"), "a\n").unwrap();
    std::fs::write(package.join(".gitignore"), "dist/\n").unwrap();
    std::fs::write(written.root_dir().join(".node-version"), "24\n").unwrap();
    commit_all(&written.root_dir());
    written
}

/// Runs the `test` task in a fresh clone with the variables `environment`,
/// recording it.
async fn record_run(
    written: &WrittenWorkspace,
    environment: &[(&str, &str)],
) -> RecordedTrace {
    let clone = GitClone::clone_repository(&written.root_dir());
    let scratch = tempfile::tempdir().unwrap();
    let (finished, mut arriving) = tokio::sync::mpsc::unbounded_channel();
    let settings = TraceSettings {
        tasks: Vec::new(),
        run: RunId(9),
        attempt: RunAttempt(1),
        shard: ShardName::from("linux-1"),
        shim: Some(TestShim::build_test_shim().unwrap().to_path_buf()),
        scratch: scratch.path().to_path_buf(),
        tool_cache: None,
    };
    let mut options = ShardOptions {
        tracing: Some(ShardTracing { settings, finished }),
        ..written.shard_options()
    };
    options.environment.extend(
        environment
            .iter()
            .map(|(name, value)| (EnvVar::from(*name), (*value).to_owned())),
    );
    let entry = build_timed_entry(&[(written.key_task(0, "test"), 1)]);
    run_quietly(clone.turbo_root(), &entry, Arc::new(NoSetups), options)
        .await
        .unwrap();
    arriving.recv().await.expect("a trace")
}

/// Judges `trace` for the `test` task in a fresh clone of the workspace.
async fn judge_at_head(
    written: &WrittenWorkspace,
    trace: &Trace,
) -> TraceFindings {
    let clone = GitClone::clone_repository(&written.root_dir());
    let root = clone.root_path();
    let graph = written.load_graph(&root, GraphWalk::Shared).await.unwrap();
    let judging = TraceJudging::list_judging(
        Some(GitHead::read_index(&root).unwrap()),
        graph.packages.clone(),
        &graph.graph.tasks,
        &BTreeSet::from([written.key_task(0, "test")]),
    );
    let bundle = StoredBundle {
        traces: vec![StoredTrace::store_trace(trace).unwrap()],
    };
    TraceFinder::open_finder(&judging)
        .find_in_bundle(bundle)
        .finish_findings()
}

/// Commits `text` to the repository's `file`.
fn change_file(written: &WrittenWorkspace, file: &str, text: &str) {
    let path = written.root_dir().join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
    commit_all(&written.root_dir());
}

#[rstest]
#[case::the_value_the_plan_hashes(&[], true)]
#[case::another_value(&[("MODE", "other")], false)]
#[tokio::test(flavor = "multi_thread")]
async fn a_trace_is_a_candidate_only_under_the_environment_it_ran_with(
    #[case] environment: &[(&str, &str)],
    #[case] holds: bool,
) {
    let written = write_tool_workspace("cat src/a.ts > /dev/null\n");
    let ran = record_run(&written, environment).await;
    assert!(ran.is_uploadable(), "{:?}", ran.hazards);
    change_file(&written, "NOTES.md", "unrelated\n");
    let found = judge_at_head(&written, &ran.trace).await;
    let key = written.key_task(0, "test");
    assert_eq!(
        found.matched.contains_key(&key),
        holds,
        "{:?}",
        found.missed
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_changed_global_dependency_leaves_a_trace_no_candidate() {
    let written = write_tool_workspace("cat src/a.ts > /dev/null\n");
    let ran = record_run(&written, &[]).await;
    change_file(&written, ".node-version", "26\n");
    let found = judge_at_head(&written, &ran.trace).await;
    let key = written.key_task(0, "test");
    assert!(!found.matched.contains_key(&key), "{found:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn any_edit_of_another_manifest_leaves_a_trace_unmatched() {
    let script = "cat ../../libs/x/package.json > /dev/null\n";
    let written = write_tool_workspace(script);
    let manifest = "libs/x/package.json";
    change_file(&written, manifest, r#"{"name":"x","version":"1.0.0"}"#);
    let ran = record_run(&written, &[]).await;
    assert!(ran.is_uploadable(), "{:?}", ran.hazards);
    change_file(&written, manifest, r#"{"name":"x","version":"2.0.0"}"#);
    let found = judge_at_head(&written, &ran.trace).await;
    let key = written.key_task(0, "test");
    assert!(!found.matched.contains_key(&key), "{found:?}");
}

#[rstest]
#[case::another_tasks_missing_output("test -e dist/x.js || true", false)]
#[case::another_tasks_missing_output_directory("test -d dist || true", false)]
#[case::its_own_missing_output("test -e coverage/x || true", true)]
#[case::a_path_no_task_declares("test -e gone.js || true", true)]
#[case::an_output_it_wrote_first(
    "mkdir -p coverage && echo > coverage/y && cat coverage/y",
    true
)]
#[case::a_listing_that_holds_an_ignored_output(
    "mkdir dist && ls . > /dev/null",
    false
)]
#[tokio::test(flavor = "multi_thread")]
async fn another_tasks_output_that_is_not_in_the_commit_blocks_the_match(
    #[case] script: &str,
    #[case] holds: bool,
) {
    let written = write_tool_workspace(&format!("{script}\n"));
    let ran = record_run(&written, &[]).await;
    assert!(ran.is_uploadable(), "{:?}", ran.hazards);
    let found = judge_at_head(&written, &ran.trace).await;
    let key = written.key_task(0, "test");
    assert_eq!(
        found.matched.contains_key(&key),
        holds,
        "{:?}",
        found.missed
    );
}

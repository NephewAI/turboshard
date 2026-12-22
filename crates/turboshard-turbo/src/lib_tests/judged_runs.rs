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

/// Writes `text` to the repository's `file`.
fn write_file(written: &WrittenWorkspace, file: &str, text: &str) {
    let path = written.root_dir().join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// Commits `text` to the repository's `file`.
fn change_file(written: &WrittenWorkspace, file: &str, text: &str) {
    write_file(written, file, text);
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

/// A lockfile in which `packages/p0` installs `is-odd` at `ODD`, which uses
/// `is-number` at `NUMBER`; `keeper`, which it installs too, always uses
/// `is-odd` 3.0.1 and `is-number` 6.0.0.
const EDGES: &str = "lockfileVersion: '9.0'
importers:
  .: {}
  packages/p0:
    dependencies:
      is-odd: {specifier: ^3, version: ODD}
      keeper: {specifier: ^1, version: 1.0.0}
EXTRApackages:
  is-odd@3.0.1: {resolution: {integrity: sha512-a}}
  is-odd@3.0.2: {resolution: {integrity: sha512-b}}
  is-number@6.0.0: {resolution: {integrity: sha512-c}}
  is-number@7.0.0: {resolution: {integrity: sha512-d}}
  keeper@1.0.0: {resolution: {integrity: sha512-f}}
  native@1.0.0: {resolution: {integrity: sha512-e}}
snapshots:
  keeper@1.0.0:
    dependencies:
      is-number: 6.0.0
      is-odd: 3.0.1
  is-odd@3.0.1:
    dependencies:
      is-number: NUMBER
  is-odd@3.0.2:
    dependencies:
      is-number: NUMBER
  is-number@6.0.0: {}
  is-number@7.0.0: {}
  native@1.0.0: {}
";

/// Writes the lockfile with the versions and the extra dependencies.
fn write_edges(odd: &str, number: &str, extra: &str) -> String {
    EDGES
        .replace("ODD", odd)
        .replace("NUMBER", number)
        .replace("EXTRA", extra)
}

/// Installs `is-odd` 3.0.1 as pnpm links it, then loads it and what it uses,
/// and looks for packages that are not there.
const INSTALL_AND_LOAD: &str = "\
store=../../node_modules/.pnpm
mkdir ../../node_modules $store $store/node_modules node_modules
for package in is-odd@3.0.1/node_modules/is-odd \
    is-number@6.0.0/node_modules/is-number; do
    mkdir $store/${package%%/*} $store/${package%/*} $store/$package
done
echo odd > $store/is-odd@3.0.1/node_modules/is-odd/index.js
echo number > $store/is-number@6.0.0/node_modules/is-number/index.js
ln -s ../../is-number@6.0.0/node_modules/is-number \
    $store/is-odd@3.0.1/node_modules/is-number
ln -s ../$store/is-odd@3.0.1/node_modules/is-odd node_modules/is-odd
cat node_modules/is-odd/index.js
cat $store/is-odd@3.0.1/node_modules/is-number/index.js
test -e node_modules/extra || true
test -e node_modules/native || true
";

const NATIVE: &str = "    optionalDependencies:
      native: {specifier: ^1, version: 1.0.0}
";
const WITH_EXTRA: &str = "      extra: {specifier: ^1, version: 1.0.0}
    optionalDependencies:
      native: {specifier: ^1, version: 1.0.0}
";

#[rstest]
#[case::nothing_moved("3.0.1", "6.0.0", NATIVE, true)]
#[case::the_importer_moved_to_a_version_another_keeps(
    "3.0.2", "6.0.0", NATIVE, false
)]
#[case::a_dependency_of_a_dependency_moved("3.0.1", "7.0.0", NATIVE, false)]
#[case::a_missing_link_is_now_declared("3.0.1", "6.0.0", WITH_EXTRA, false)]
#[tokio::test(flavor = "multi_thread")]
async fn a_trace_holds_only_while_every_link_it_followed_does(
    #[case] odd: &str,
    #[case] number: &str,
    #[case] extra: &str,
    #[case] holds: bool,
) {
    let written = write_tool_workspace(INSTALL_AND_LOAD);
    let manifest = format!(
        concat!(
            r#"{{"name":"{}","version":"1.0.0","#,
            r#""scripts":{{"test":"sh run.sh"}},"#,
            r#""dependencies":{{"is-odd":"^3","keeper":"^1"}}}}"#,
        ),
        written.name_package(0),
    );
    change_file(&written, "packages/p0/package.json", &manifest);
    let lock = write_edges("3.0.1", "6.0.0", NATIVE);
    change_file(&written, "pnpm-lock.yaml", &lock);
    let ran = record_run(&written, &[]).await;
    assert!(ran.is_uploadable(), "{:?}", ran.hazards);
    let lock = write_edges(odd, number, extra);
    // The lockfile may be as it was, so one commit holds it and the note.
    write_file(&written, "pnpm-lock.yaml", &lock);
    change_file(&written, "NOTES.md", "moved\n");
    let found = judge_at_head(&written, &ran.trace).await;
    let key = written.key_task(0, "test");
    assert_eq!(
        found.matched.contains_key(&key),
        holds,
        "{:?}",
        found.missed
    );
}

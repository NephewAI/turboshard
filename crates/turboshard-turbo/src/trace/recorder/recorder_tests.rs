//! Real processes run under the recorder, and the traces they leave.

mod helpers;

use rstest::rstest;

use self::helpers::{TracedRepository, TracedRun};
use crate::trace::{
    Hazard, PackageResolution, PackageVersion, TraceRecorder, TraceSettings,
};
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskKey};

/// The blob id git gives the text `hello` and a newline.
const HELLO_BLOB: &str = "ce013625030ba8dba906f756967f9e9ca394464a";

/// A static program whose header says it is position-independent, which the
/// filter cannot tell from a library, so the trace cannot be complete.
const PIE_SCRIPT: &str = "cp \"$(command -v static-busybox)\" pie; \
    chmod u+w pie; \
    printf '\\003' | dd of=pie bs=1 seek=16 conv=notrunc 2>/dev/null; \
    ./pie cat src/a.txt > /dev/null; true";

/// A Node script that reads a file, probes a missing one and lists a directory.
const NODE_SCRIPT: &str = "node -e \"const fs = require('fs'); \
    fs.readFileSync('src/a.txt'); fs.existsSync('src/missing.txt'); \
    fs.readdirSync('src')\"";

/// A script that runs the tool, which reads an input.
const TOOL: &str = "#!/bin/sh\ncat src/in.txt > /dev/null\n";

/// Closes every inherited descriptor, puts a file of its own on the number the
/// shim keeps its log on, then makes a call the shim logs; the file must stay
/// empty.
const REUSE_SCRIPT: &str = "cat src/a.txt > /dev/null; \
    for f in /proc/$$/fd/*; do n=${f##*/}; \
    [ \"$n\" -gt 2 ] && eval \"exec $n>&-\"; done; \
    exec 600>mine.txt; [ -e src/b.txt ]; exec 600>&-; [ ! -s mine.txt ]";

#[rstest]
#[case::reads_a_file(
    &[("src/a.txt", "hello\n")],
    "cat src/a.txt > /dev/null",
    |run: &TracedRun| {
        assert_eq!(run.find_blob("src/a.txt").as_deref(), Some(HELLO_BLOB));
    },
)]
#[case::probes_a_missing_file(
    &[("src/a.txt", "x")],
    "test -e src/missing.txt; true",
    |run: &TracedRun| assert!(run.has_absent("src/missing.txt")),
)]
#[case::lists_a_directory(
    &[("src/a.txt", "x"), ("src/b.txt", "y")],
    "ls src > /dev/null",
    |run: &TracedRun| {
        let names = run.list_names("src");
        assert_eq!(names, Some(vec!["a.txt", "b.txt"]));
    },
)]
#[case::runs_a_child_binary(
    &[("scripts/tool.sh", TOOL), ("src/in.txt", "x")],
    "./scripts/tool.sh",
    |run: &TracedRun| {
        assert!(run.has_run("scripts/tool.sh"));
        assert!(run.has_read("src/in.txt"));
    },
)]
#[case::node_reads_probes_and_lists(
    &[("src/a.txt", "hello\n"), ("src/b.txt", "y")],
    NODE_SCRIPT,
    |run: &TracedRun| {
        assert_eq!(run.find_blob("src/a.txt").as_deref(), Some(HELLO_BLOB));
        assert!(run.has_absent("src/missing.txt"));
        assert_eq!(run.list_names("src"), Some(vec!["a.txt", "b.txt"]));
    },
)]
#[case::a_static_program_reads_a_file(
    &[("src/a.txt", "hello\n")],
    "static-busybox cat src/a.txt > /dev/null",
    |run: &TracedRun| {
        assert_eq!(run.find_blob("src/a.txt").as_deref(), Some(HELLO_BLOB));
    },
)]
#[case::a_static_program_lists_a_directory(
    &[("src/a.txt", "x"), ("src/b.txt", "y")],
    "static-busybox ls src > /dev/null",
    |run: &TracedRun| {
        assert_eq!(run.list_names("src"), Some(vec!["a.txt", "b.txt"]));
    },
)]
#[case::a_root_that_execs_a_static_program(
    &[("src/a.txt", "hello\n")],
    "exec static-busybox cat src/a.txt > /dev/null",
    |run: &TracedRun| {
        assert_eq!(run.find_blob("src/a.txt").as_deref(), Some(HELLO_BLOB));
    },
)]
#[case::drops_a_file_the_task_made(
    &[("src/a.txt", "x")],
    "mkdir -p out; echo made > out/new.txt; cat out/new.txt > /dev/null",
    |run: &TracedRun| assert!(!run.has_read("out/new.txt")),
)]
#[case::keeps_system_files_apart(
    &[("src/a.txt", "x")],
    "cat src/a.txt > /dev/null",
    |run: &TracedRun| {
        let trace = &run.recorded.trace;
        assert!(trace.outside_paths().any(|path| path.starts_with('/')));
        assert!(trace.read_files().all(|(path, _)| !path.starts_with('/')));
    },
)]
fn a_task_leaves_the_trace_of_what_it_touched(
    #[case] files: &[(&str, &str)],
    #[case] script: &str,
    #[case] check: fn(&TracedRun),
) {
    let repository = TracedRepository::open(files, &[]);
    if script.starts_with("./") {
        repository.make_executable("scripts/tool.sh");
    }
    let run = repository.run_script(script);
    assert!(
        run.recorded.hazards.is_empty(),
        "{:?}",
        run.recorded.hazards
    );
    check(&run);
}

#[rstest]
#[case::a_tracked_file_is_overwritten(
    &[("src/tracked.txt", "one\n")], &["src/tracked.txt"],
    "echo two > src/tracked.txt",
    &[Hazard::WroteTracked("src/tracked.txt".to_owned())],
)]
#[case::an_untracked_file_is_written(
    &[("src/tracked.txt", "one\n")], &["src/tracked.txt"],
    "mkdir -p out; echo two > out/new.txt",
    &[],
)]
#[case::a_child_drops_the_preload(
    &[("src/a.txt", "one\n")], &[],
    "env -u LD_PRELOAD cat src/a.txt > /dev/null",
    &[Hazard::Incomplete],
)]
#[case::a_child_is_a_position_independent_static_program(
    &[("src/a.txt", "one\n")], &[],
    PIE_SCRIPT,
    &[Hazard::Incomplete],
)]
#[case::a_read_file_is_renamed_away_and_back(
    &[("src/a.txt", "one\n")], &[],
    "cat src/a.txt > /dev/null; mv src/a.txt src/b.txt; mv src/b.txt src/a.txt",
    &[],
)]
#[case::a_program_stays_single_threaded(
    &[], &[],
    "[ \"$(awk '/^Threads/ {print $2}' /proc/self/status)\" = 1 ]",
    &[],
)]
#[case::a_program_reuses_the_log_descriptor(
    &[("src/a.txt", "one\n"), ("src/b.txt", "two\n")], &[],
    REUSE_SCRIPT,
    &[],
)]
#[case::the_task_fails(
    &[("src/a.txt", "one\n")], &[],
    "cat src/a.txt > /dev/null; exit 3",
    &[Hazard::TaskFailed],
)]
fn a_trace_is_uploadable_only_without_hazards(
    #[case] files: &[(&str, &str)],
    #[case] tracked: &[&str],
    #[case] script: &str,
    #[case] wanted: &[Hazard],
) {
    let repository = TracedRepository::open(files, tracked);
    let run = repository.run_script(script);
    assert_eq!(run.recorded.hazards, wanted);
    assert_eq!(run.recorded.is_uploadable(), wanted.is_empty());
}

/// Starts a grandchild that waits on `go`, reads a file, then writes `done`.
const DAEMON_SCRIPT: &str = "( read _ < go; cat src/late.txt > /dev/null; \
                             echo ok > done ) > /dev/null 2>&1 &";

#[test]
fn a_grandchild_that_reads_after_its_parent_exits_is_still_recorded() {
    let files = [("src/late.txt", "late\n")];
    let repository = TracedRepository::open(&files, &[]);
    repository.make_fifos(&["go", "done"]);
    let command = repository.watch_command("sh", &["-c", DAEMON_SCRIPT]);
    let output = std::process::Command::from(command)
        .output()
        .expect("the parent runs");
    assert_eq!(repository.pass_through_fifos("go", "done"), "ok");
    let run = repository.finish_run(&output);
    assert!(
        run.recorded.hazards.is_empty(),
        "{:?}",
        run.recorded.hazards
    );
    let mut reads = run.recorded.trace.read_files();
    assert!(reads.any(|(path, _)| path == "src/late.txt"));
}

#[test]
fn node_modules_reads_collapse_to_the_package_version() {
    let package = "node_modules/.pnpm/x@1.0.0/node_modules/x";
    let manifest = format!("{package}/package.json");
    let entry = format!("{package}/index.js");
    let files = [
        (
            &*manifest,
            r#"{"name":"x","version":"1.0.0","main":"index.js"}"#,
        ),
        (&*entry, "module.exports = 1;\n"),
        ("app/index.js", "require('x');\n"),
    ];
    let repository = TracedRepository::open(&files, &[]);
    let installed = "../../node_modules/.pnpm/x@1.0.0/node_modules/x";
    repository.link_file(installed, "app/node_modules/x");
    let run = repository.run_script("node app/index.js");
    let trace = &run.recorded.trace;
    let wanted = PackageResolution {
        name: "x".to_owned(),
        version: PackageVersion("1.0.0".to_owned()),
    };
    assert_eq!(trace.resolutions, vec![wanted]);
    let inside = |path: &str| path.contains("node_modules");
    assert!(trace.read_files().all(|(path, _)| !inside(path)));
    assert!(trace.absent_paths().all(|path| !inside(path)));
    assert!(trace.listed_directories().all(|(path, _)| !inside(path)));
    assert!(trace.read_files().any(|(path, _)| path == "app/index.js"));
}

#[test]
fn a_task_that_creates_and_deletes_an_ignored_directory_stays_uploadable() {
    let files = [
        (".gitignore", "coverage/\n"),
        ("src/a.txt", "x\n"),
        ("pkg/keep.txt", "k\n"),
    ];
    let repository = TracedRepository::open(&files, &["src/a.txt"]);
    let run = repository.run_script(
        "ls pkg > /dev/null; mkdir -p pkg/coverage/.tmp; \
         ls pkg/coverage/.tmp > /dev/null; \
         cat pkg/coverage/.tmp/../../keep.txt > /dev/null; \
         rm -rf pkg/coverage",
    );
    assert_eq!(run.recorded.hazards, Vec::<Hazard>::new());
    assert!(run.recorded.is_uploadable());
}

#[rstest]
#[case::under_vitest_state(".local/share/vitest/.vitest-secret-token", true)]
#[case::beside_vitest_state(".local/share/other/token", false)]
#[case::elsewhere_in_home(".npmrc", false)]
fn a_read_under_the_vitest_state_of_home_is_not_an_outside_read(
    #[case] relative: &str,
    #[case] dropped: bool,
) {
    let home = tempfile::tempdir().unwrap();
    TracedRepository::write_file(home.path(), relative, "secret\n");
    let repository = TracedRepository::open_at_home(
        &[("src/a.txt", "x\n")],
        &[],
        &[],
        Some(home.path()),
    );
    let target = home.path().join(relative);
    let run = repository
        .run_script(&format!("cat '{}' > /dev/null", target.display()));
    let mut outside = run.recorded.trace.outside_paths();
    let wanted = home.path().join(relative);
    let canonical = std::fs::canonicalize(&wanted).unwrap();
    let seen = outside.any(|path| {
        path == wanted.to_str().unwrap() || path == canonical.to_str().unwrap()
    });
    assert_eq!(seen, !dropped);
}

#[rstest]
#[case::no_shim(None)]
#[case::a_missing_shim(Some(std::path::PathBuf::from(
    "/no/such/trace-shim.so"
)))]
fn a_recorder_without_a_shim_does_not_open(
    #[case] shim: Option<std::path::PathBuf>,
) {
    let dir = tempfile::tempdir().unwrap();
    let settings = TraceSettings {
        tasks: Vec::new(),
        run: RunId(1),
        attempt: RunAttempt(1),
        shard: ShardName::from("linux-1"),
        home: None,
        shim,
        scratch: dir.path().to_path_buf(),
        tool_cache: None,
    };
    let opened = TraceRecorder::open_recorder(dir.path(), settings);
    let reason = opened.expect_err("no recorder opens").to_string();
    assert_eq!(reason, "tracing is off: this platform has no preload shim");
}

#[test]
fn a_task_whose_log_directory_cannot_be_made_runs_without_a_trace() {
    let repository = TracedRepository::open(&[("src/a.txt", "x")], &[]);
    repository.remove_scratch();
    let command = repository.watch_command("true", &[]);
    let status = std::process::Command::from(command).status().unwrap();
    assert!(status.success());
    let task = "app#check".parse::<TaskKey>().unwrap();
    repository.recorder.finish_task(&task, true);
    assert!(repository.recorder.collect_traces().is_empty());
}

/// Reads a file, says so on `done`, then waits on `go` before it ends.
const PAUSED_SCRIPT: &str =
    "cat src/a.txt > /dev/null; echo read > done; read _ < go";

#[test]
fn an_input_another_process_changes_during_the_task_holds_the_trace_back() {
    let repository = TracedRepository::open(&[("src/a.txt", "one\n")], &[]);
    repository.make_fifos(&["go", "done"]);
    let command = repository.watch_command("sh", &["-c", PAUSED_SCRIPT]);
    let task = std::thread::spawn(move || {
        std::process::Command::from(command)
            .output()
            .expect("the task runs")
    });
    assert_eq!(repository.read_fifo("done"), "read");
    repository.write_file_now("src/a.txt", "two\n");
    repository.write_fifo("go");
    let run = repository.finish_run(&task.join().expect("the task ends"));
    assert_eq!(
        run.recorded.hazards,
        [Hazard::InputChanged("src/a.txt".to_owned())]
    );
}

#[rstest]
#[case::the_tool_cache_is_named(
    true,
    "/opt/hostedtoolcache/node/24.2.0/x64/bin/node"
)]
#[case::the_tool_cache_is_not_named(false, "")]
fn a_read_under_the_runners_tool_cache_is_recorded_under_the_hosted_one(
    #[case] named: bool,
    #[case] hosted: &str,
) {
    let cache = tempfile::tempdir().unwrap();
    let cache_path = std::fs::canonicalize(cache.path()).unwrap();
    let tool = cache_path.join("node/24.2.0/x64/bin/node");
    std::fs::create_dir_all(tool.parent().unwrap()).unwrap();
    std::fs::write(&tool, "x").unwrap();
    let repository = TracedRepository::open_with_tool_cache(
        &[("src/a.txt", "x")],
        named.then_some(cache_path.as_path()),
    );
    let run =
        repository.run_script(&format!("cat '{}' > /dev/null", tool.display()));
    let raw = tool.to_str().unwrap();
    let mut outside = run.recorded.trace.outside_paths();
    if named {
        assert!(outside.any(|path| path == hosted));
    } else {
        assert!(outside.any(|path| path == raw));
    }
}

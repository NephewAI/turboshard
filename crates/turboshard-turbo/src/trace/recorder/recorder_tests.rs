//! Real processes run under the recorder, and the traces they leave.

mod helpers;

use rstest::rstest;

use self::helpers::{TracedRepository, TracedRun};
use crate::trace::{Hazard, PackageResolution, PackageVersion};

/// The blob id git gives the text `hello` and a newline.
const HELLO_BLOB: &str = "ce013625030ba8dba906f756967f9e9ca394464a";

#[rstest]
#[case::reads_a_file(
    &[("src/a.txt", "hello\n")],
    "cat src/a.txt > /dev/null",
    |run: &TracedRun| {
        let found = run.recorded.trace.read_files().find(|(path, _)| *path == "src/a.txt");
        assert_eq!(found.map(|(_, blob)| blob.to_string()).as_deref(), Some(HELLO_BLOB));
    },
)]
#[case::probes_a_missing_file(
    &[("src/a.txt", "x")],
    "test -e src/missing.txt; true",
    |run: &TracedRun| {
        assert!(run.recorded.trace.absent_paths().any(|path| path == "src/missing.txt"));
    },
)]
#[case::lists_a_directory(
    &[("src/a.txt", "x"), ("src/b.txt", "y")],
    "ls src > /dev/null",
    |run: &TracedRun| {
        let listed = run.recorded.trace.listed_directories().find(|(path, _)| *path == "src");
        assert_eq!(listed.map(|(_, names)| names), Some(vec!["a.txt", "b.txt"]));
    },
)]
#[case::runs_a_child_binary(
    &[("scripts/tool.sh", "#!/bin/sh\ncat src/in.txt > /dev/null\n"), ("src/in.txt", "x")],
    "./scripts/tool.sh",
    |run: &TracedRun| {
        let trace = &run.recorded.trace;
        assert!(trace.executed_programs().any(|path| path == "scripts/tool.sh"));
        assert!(trace.read_files().any(|(path, _)| path == "src/in.txt"));
    },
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
    let Some(repository) = TracedRepository::open(files, &[]) else {
        return;
    };
    if script.starts_with("./") {
        repository.make_executable("scripts/tool.sh");
    }
    let run = repository.run_script(script);
    assert!(run.recorded.hazards.is_empty(), "{:?}", run.recorded.hazards);
    check(&run);
}

#[test]
fn a_grandchild_that_reads_after_its_parent_exits_is_still_recorded() {
    let Some(repository) = TracedRepository::open(&[("src/late.txt", "late\n")], &[]) else {
        return;
    };
    let root = repository.root().to_path_buf();
    for name in ["go", "done"] {
        let made = std::process::Command::new("mkfifo")
            .arg(root.join(name))
            .status()
            .expect("mkfifo starts");
        assert!(made.success());
    }
    let command = repository.watch_command(
        "sh",
        &[
            "-c",
            "( read _ < go; cat src/late.txt > /dev/null; echo ok > done ) > /dev/null 2>&1 &",
        ],
    );
    let output = std::process::Command::from(command).output().expect("the parent runs");
    std::fs::write(root.join("go"), "go\n").expect("the grandchild waits for go");
    assert_eq!(std::fs::read_to_string(root.join("done")).expect("done").trim(), "ok");
    let run = repository.finish_run(&output);
    assert!(run.recorded.hazards.is_empty(), "{:?}", run.recorded.hazards);
    assert!(run.recorded.trace.read_files().any(|(path, _)| path == "src/late.txt"));
}

#[test]
fn node_modules_reads_collapse_to_the_package_version() {
    let package = "node_modules/.pnpm/x@1.0.0/node_modules/x";
    let files = [
        (&*format!("{package}/package.json"), r#"{"name":"x","version":"1.0.0","main":"index.js"}"#),
        (&*format!("{package}/index.js"), "module.exports = 1;\n"),
        ("app/index.js", "require('x');\n"),
    ];
    let Some(repository) = TracedRepository::open(&files, &[]) else {
        return;
    };
    std::fs::create_dir_all(repository.root().join("app/node_modules")).expect("a directory");
    std::os::unix::fs::symlink(
        "../../node_modules/.pnpm/x@1.0.0/node_modules/x",
        repository.root().join("app/node_modules/x"),
    )
    .expect("a link");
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
fn an_io_uring_setup_attempt_gets_enosys() {
    let Some(repository) = TracedRepository::open(&[("src/a.txt", "x")], &[]) else {
        return;
    };
    let run = repository.run_script("perl -e 'syscall(425, 0, 0); print $! + 0'");
    assert_eq!(run.stdout, "38");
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
#[case::the_task_fails(
    &[("src/a.txt", "one\n")], &[],
    "cat src/a.txt > /dev/null; exit 3",
    &[Hazard::TaskFailed],
)]
fn a_trace_with_a_hazard_is_not_uploadable(
    #[case] files: &[(&str, &str)],
    #[case] tracked: &[&str],
    #[case] script: &str,
    #[case] wanted: &[Hazard],
) {
    let Some(repository) = TracedRepository::open(files, tracked) else {
        return;
    };
    let run = repository.run_script(script);
    assert_eq!(run.recorded.hazards, wanted);
    assert_eq!(run.recorded.is_uploadable(), wanted.is_empty());
}

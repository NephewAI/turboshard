//! Calls and conditions at the edges: odd arguments, a task nobody traces and
//! a process out of descriptors.

use std::fs::File;

use rstest::rstest;
use tempfile::tempdir;
use turborepo_process::Syscall;
use turboshard_plan::{RunAttempt, RunId, ShardName};

use super::helpers::{TracedRepository, TracedRun};
use crate::trace::{Hazard, TraceRecorder, TraceSettings};

/// A `perl` command that runs `setup`, then makes the system call `call` with
/// `arguments`. Perl needs variables, not constants, for the buffers a call
/// may write.
fn perl_call(call: Syscall, setup: &str, arguments: &str) -> String {
    let number = call.number().expect("the call exists on this architecture");
    format!("perl -e '{setup} syscall({number}, {arguments})'")
}

/// A `perl` command that opens `path` through `openat2` with the flags `how`.
fn perl_openat2(path: &str, how: &str) -> String {
    let setup = format!("$p = \"{path}\"; $h = pack(\"QQQ\", {how});");
    perl_call(Syscall::Openat2, &setup, "-100, $p, $h, 24")
}

#[rstest]
#[case::a_path_pointer_that_points_nowhere(
    perl_call(Syscall::Openat, "", "-100, 1, 0, 0"),
    &[Hazard::Incomplete],
    |_: &TracedRun| {},
)]
#[case::a_path_longer_than_the_kernel_takes(
    perl_call(Syscall::Openat, "$p = \"a\" x 5000;", "-100, $p, 0, 0"),
    &[Hazard::Incomplete],
    |_: &TracedRun| {},
)]
#[case::a_status_call_on_a_pipe_has_no_path(
    perl_call(
        Syscall::Statx,
        "$p = \"\"; $b = \"\\0\" x 512;",
        "1, $p, 4096, 4095, $b",
    ),
    &[],
    |run: &TracedRun| assert!(!run.has_read("")),
)]
#[case::an_openat2_that_reads(
    perl_openat2("src/a.txt", "0, 0, 0"),
    &[],
    |run: &TracedRun| assert!(run.has_read("src/a.txt")),
)]
#[case::an_openat2_that_writes(
    perl_openat2("out.txt", "65, 420, 0"),
    &[],
    |run: &TracedRun| assert!(!run.has_read("out.txt")),
)]
fn an_unusual_call_is_read_or_marks_the_trace_incomplete(
    #[case] script: String,
    #[case] wanted: &[Hazard],
    #[case] check: fn(&TracedRun),
) {
    let Some(repository) = TracedRepository::open(&[("src/a.txt", "x")], &[])
    else {
        return;
    };
    let run = repository.run_script(&script);
    assert_eq!(run.recorded.hazards, wanted);
    check(&run);
}

#[rstest]
#[case::a_task_the_settings_name(&["check"], 1)]
#[case::a_task_the_settings_do_not_name(&["lint"], 0)]
fn only_the_tasks_the_settings_name_are_traced(
    #[case] named: &[&str],
    #[case] traces: usize,
) {
    let Some(repository) = TracedRepository::open_tracing(&[], &[], named)
    else {
        return;
    };
    assert_eq!(repository.count_traces_of("true"), traces);
}

/// Opens descriptors until the process can open no more.
fn use_up_descriptors() -> Vec<File> {
    std::iter::from_fn(|| File::open("/dev/null").ok()).collect()
}

#[test]
fn a_task_whose_watch_cannot_start_runs_without_a_trace() {
    let Some(repository) = TracedRepository::open(&[], &[]) else {
        return;
    };
    let used = use_up_descriptors();
    let command = repository.watch_command("true", &[]);
    drop(used);
    let output = std::process::Command::from(command)
        .output()
        .expect("the program runs");
    assert!(output.status.success());
    assert_eq!(repository.count_traces_of("true"), 1);
}

#[test]
fn a_recorder_cannot_open_in_a_process_out_of_descriptors() {
    let dir = tempdir().expect("a temporary directory");
    let settings = TraceSettings {
        tasks: Vec::new(),
        run: RunId(7),
        attempt: RunAttempt(1),
        shard: ShardName::from("linux-1"),
        home: None,
    };
    let used = use_up_descriptors();
    let opened = TraceRecorder::open_recorder(dir.path(), settings);
    drop(used);
    assert!(opened.is_err());
}

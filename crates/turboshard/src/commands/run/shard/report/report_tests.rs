//! What a shard reports to the runner.

use std::time::Duration;

use rstest::rstest;
use turboshard_plan::{CapName, ShardName, TaskKey};
use turboshard_setups::protocol::{EntryFile, RunnerProtocol};
use turboshard_setups::{
    FailedSetupError, SetupTiming, SetupVerdict, StepOutput,
};
use turboshard_turbo::{SummaryTask, TaskExecution, TaskExitCode, TaskHashing};

use super::ShardReport;

/// How a task ended: its exit code and its first error line.
type Ended = (Option<i32>, Option<&'static str>);

/// A setup, when it started and ended in milliseconds, and how it ended.
type Timed = (&'static str, u64, u64, SetupVerdict);

/// Builds a task that ended as `execution` says.
fn build_task(id: &str, execution: Option<Ended>) -> SummaryTask {
    SummaryTask {
        task_id: id.parse::<TaskKey>().unwrap(),
        hash: None,
        execution: execution.map(|(exit_code, error)| TaskExecution {
            exit_code: exit_code.map(TaskExitCode),
            error: error.map(str::to_owned),
        }),
        hashing: TaskHashing::default(),
    }
}

fn build_setup_failure() -> FailedSetupError {
    FailedSetupError {
        capability: CapName::from("boom"),
        reason: String::from("exit 1"),
    }
}

fn build_output(name: &str, value: &str) -> StepOutput {
    StepOutput {
        name: name.to_owned(),
        value: value.to_owned(),
    }
}

#[rstest]
#[case::nothing_failed("nothing", &[], false, &[], &[])]
#[case::a_failed_task(
    "task",
    &[build_task("p0#check", Some((Some(1), Some("boom"))))],
    false, &[], &[]
)]
#[case::a_task_with_no_error_or_exit(
    "bare_task",
    &[build_task("p0#check", None), build_task("p1#check", Some((None, None)))],
    false, &[], &[]
)]
#[case::a_failed_setup("setup", &[], true, &[], &[])]
#[case::tasks_and_a_setup(
    "both",
    &[
        build_task("p0#check", Some((Some(2), Some("a | b")))),
        build_task("p1#build", Some((None, Some("")))),
    ],
    true, &[], &[]
)]
#[case::setup_times(
    "timings",
    &[],
    false,
    &[
        ("fine", 1500, 4250, SetupVerdict::Ready),
        ("broken", 1500, 1700, SetupVerdict::Failed),
    ],
    &[]
)]
#[case::step_outputs(
    "outputs",
    &[build_task("p0#check", Some((Some(1), None)))],
    false,
    &[],
    &[build_output("cache-hit", "true"), build_output("tag", "v1 2")]
)]
fn each_failure_is_one_annotation_one_row_and_one_failed_output(
    #[case] name: &str,
    #[case] tasks: &[SummaryTask],
    #[case] setup_failed: bool,
    #[case] timed: &[Timed],
    #[case] outputs: &[StepOutput],
) {
    let setup = setup_failed.then(build_setup_failure);
    let timings: Vec<SetupTiming> = timed
        .iter()
        .map(|(capability, started, ended, verdict)| SetupTiming {
            capability: CapName::from(*capability),
            started: Duration::from_millis(*started),
            ended: Duration::from_millis(*ended),
            verdict: *verdict,
        })
        .collect();
    let shard = ShardName::from("linux 1/2");
    let report = ShardReport {
        shard: &shard,
        failed: tasks,
        setup: setup.as_ref(),
        timings: &timings,
        outputs,
    };
    let mut protocol =
        RunnerProtocol::new(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    report.write_failure_report(&mut protocol).unwrap();
    let written = String::from_utf8_lossy(&protocol.outputs);
    let entries = written.parse::<EntryFile>().unwrap();
    let entries: Vec<String> = entries
        .file_entries()
        .iter()
        .map(|entry| format!("{}={:?}", entry.name, entry.value))
        .collect();
    insta::assert_snapshot!(
        name,
        format!(
            "log:\n{}\nsummary:\n{}\noutputs:\n{}\n",
            String::from_utf8_lossy(&protocol.log),
            String::from_utf8_lossy(&protocol.summary),
            entries.join("\n")
        )
    );
}

#[rstest]
#[case::an_error_over_an_exit_code(Some((Some(3), Some("x"))), "x")]
#[case::an_empty_error_falls_to_the_exit_code(
    Some((Some(3), Some(""))),
    "exit 3"
)]
#[case::no_error_falls_to_the_exit_code(Some((Some(3), None)), "exit 3")]
#[case::neither(Some((None, None)), "failed")]
#[case::no_execution(None, "failed")]
fn a_failure_is_described_by_its_error_else_its_exit_code_else_failed(
    #[case] execution: Option<Ended>,
    #[case] wanted: &str,
) {
    let task = build_task("p#check", execution);
    assert_eq!(ShardReport::describe_failure(&task), wanted);
}

//! The verdict rules and concluding a verdict.

use std::sync::atomic::{AtomicUsize, Ordering};

use rstest::rstest;
use tracing_subscriber::filter::LevelFilter;

use super::*;
use crate::commands::commands_tests::helpers::run_case_on_runtime;
use crate::lib_tests::helpers::{CaptureBuffer, StoppedBlocks};
use crate::logging::LoggingSetup;
use JobResult::{Cancelled, Failure, Skipped, Success};
use NewerRun::{Absent, Exists};

const ONE: JobCount = JobCount(1);
const TWO: JobCount = JobCount(2);

#[rstest]
#[case::all_green(
    Success, &[Success, Success], Absent, GateVerdict::AllSucceeded, false
)]
#[case::skipped_is_green(
    Success, &[Skipped, Success], Absent, GateVerdict::AllSucceeded, false
)]
#[case::no_other_jobs(
    Success, &[], Absent, GateVerdict::AllSucceeded, false
)]
#[case::one_failed(
    Success, &[Failure, Success], Exists, GateVerdict::JobsFailed(ONE), false
)]
#[case::failed_beats_cancelled(
    Success, &[Failure, Cancelled, Failure], Exists,
    GateVerdict::JobsFailed(TWO), false
)]
#[case::plan_failed(
    Failure, &[Success], Absent, GateVerdict::JobsFailed(ONE), false
)]
#[case::cancelled_and_replaced(
    Success, &[Cancelled, Success], Exists, GateVerdict::Replaced(ONE), true
)]
#[case::cancelled_alone(
    Success, &[Cancelled, Cancelled], Absent,
    GateVerdict::CancelledWithNoNewerRun(TWO), true
)]
#[case::plan_cancelled(
    Cancelled, &[Success], Exists, GateVerdict::Replaced(ONE), true
)]
#[case::plan_skipped(
    Skipped, &[Success, Skipped], Absent,
    GateVerdict::PlanDidNotRun(Skipped), false
)]
fn the_rules_pass_all_green_then_fail_on_a_failure_then_ask_about_a_cancel(
    #[case] plan: JobResult,
    #[case] others: &[JobResult],
    #[case] newer: NewerRun,
    #[case] wanted: GateVerdict,
    #[case] asks: bool,
) {
    let results = JobResults(others.iter().copied().chain([plan]).collect());
    let asked = AtomicUsize::new(0);
    let lookup = async || {
        asked.fetch_add(1, Ordering::Relaxed);
        Ok(newer)
    };
    let judged = GateVerdict::judge_jobs(&results, plan, lookup);
    assert_eq!(run_case_on_runtime(judged).unwrap().unwrap(), wanted);
    assert_eq!(asked.load(Ordering::Relaxed), usize::from(asks));
}

#[rstest]
#[case::requested_pass(
    GateVerdict::Requested(VerdictOutcome::Pass, "covered".into()),
    None
)]
#[case::all_succeeded(GateVerdict::AllSucceeded, None)]
#[case::replaced(GateVerdict::Replaced(JobCount(1)), None)]
#[case::requested_fail(
    GateVerdict::Requested(VerdictOutcome::Fail, "held".into()),
    Some("the gate failed: held")
)]
#[case::jobs_failed(
    GateVerdict::JobsFailed(JobCount(2)),
    Some("the gate failed: failed: 2 jobs")
)]
#[case::cancelled_alone(
    GateVerdict::CancelledWithNoNewerRun(JobCount(1)),
    Some(
        "the gate failed: cancelled (1 job), and no newer run replaced this one"
    )
)]
#[case::plan_did_not_run(
    GateVerdict::PlanDidNotRun(Skipped),
    Some("the gate failed: the plan job didn't succeed: it was skipped")
)]
fn a_pass_is_one_notice_and_a_fail_an_error_carrying_its_reason(
    #[case] verdict: GateVerdict,
    #[case] failed: Option<&str>,
) {
    let seen = CaptureBuffer::default();
    let logging = LoggingSetup::with_level(LevelFilter::WARN);
    let subscriber = logging.build_subscriber(seen.clone());
    tracing::subscriber::with_default(subscriber, || {
        let concluded = verdict.clone().conclude_gate();
        let message = concluded.err().map(|error| error.to_string());
        assert_eq!(message.as_deref(), failed);
    });
    let text = StoppedBlocks::collect_outside_text(&seen.written_text());
    if failed.is_none() {
        assert!(text.starts_with("::notice title=Gate passed::"));
        assert_eq!(text.matches('\n').count(), 1, "{text:?}");
    } else {
        assert!(text.is_empty(), "{text:?}");
    }
}

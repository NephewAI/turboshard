//! Properties of the rules and of concluding a verdict.

use std::sync::atomic::{AtomicUsize, Ordering};

use bolero::check;

use super::*;
use crate::commands::gate::tests::support::{
    FourJobResults, apply_verdict_rules,
};
use crate::commands::tests::support::mock::run_case_on_runtime;
use tracing_subscriber::filter::LevelFilter;
use crate::logging::LoggingSetup;
use crate::tests::support::{CaptureBuffer, StoppedBlocks};

#[test]
fn the_rules_pass_all_green_then_fail_on_a_failure_then_ask_about_a_cancel() {
    check!()
        .with_type::<(FourJobResults, NewerRun)>()
        .exhaustive()
        .for_each(|&(jobs, newer)| {
            let (plan, first, second, third) = jobs;
            let results = JobResults(vec![first, second, third, plan]);
            let asked = AtomicUsize::new(0);
            let lookup = async || {
                asked.fetch_add(1, Ordering::Relaxed);
                Ok(newer)
            };
            let got = run_case_on_runtime(GateVerdict::judge_jobs(
                &results, plan, lookup,
            ));
            let (wanted, asks) = apply_verdict_rules(jobs, newer);
            assert_eq!(got.ok().and_then(Result::ok), Some(wanted));
            assert_eq!(asked.load(Ordering::Relaxed), usize::from(asks));
        });
}

#[test]
fn a_pass_is_one_notice_and_a_fail_an_error_carrying_its_reason() {
    check!().with_type::<GateVerdict>().for_each(|verdict| {
        let seen = CaptureBuffer::default();
        let logging = LoggingSetup::with_level(LevelFilter::WARN);
        let subscriber = logging.build_subscriber(seen.clone());
        tracing::subscriber::with_default(subscriber, || {
            let concluded = verdict.clone().conclude_gate();
            let failed = concluded.err().map(|error| error.to_string());
            assert_eq!(
                failed,
                (VerdictOutcome::from(verdict) == VerdictOutcome::Fail)
                    .then(|| format!("the gate failed: {verdict}"))
            );
        });
        let text = StoppedBlocks::collect_outside_text(&seen.written_text());
        match VerdictOutcome::from(verdict) {
            VerdictOutcome::Pass => {
                assert!(text.starts_with("::notice title=Gate passed::"));
                assert_eq!(text.matches('\n').count(), 1, "{text:?}");
            }
            VerdictOutcome::Fail => assert!(text.is_empty(), "{text:?}"),
        }
    });
}

#[test]
fn a_verdict_reads_as_its_reason() {
    check!().with_type::<GateVerdict>().for_each(|verdict| {
        let wanted = match verdict {
            GateVerdict::Requested(_, message) => message.clone(),
            GateVerdict::AllSucceeded => {
                String::from("every job succeeded or was skipped")
            }
            GateVerdict::JobsFailed(jobs) => format!("failed: {jobs}"),
            GateVerdict::Replaced(jobs) => {
                format!("cancelled ({jobs}), replaced by a newer run")
            }
            GateVerdict::CancelledWithNoNewerRun(jobs) => format!(
                "cancelled ({jobs}), and no newer run replaced this one"
            ),
            GateVerdict::PlanDidNotRun(plan) => {
                format!("the plan job didn't succeed: it was {plan}")
            }
        };
        assert_eq!(verdict.to_string(), wanted);
    });
}

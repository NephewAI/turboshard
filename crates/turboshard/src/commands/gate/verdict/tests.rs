//! Properties of the rules and of concluding a verdict.

use std::sync::atomic::{AtomicUsize, Ordering};

use bolero::check;

use super::*;
use crate::commands::gate::tests::support::{
    FourJobResults, apply_verdict_rules,
};
use crate::commands::tests::support::mock::RuntimeBlock;
use crate::environment::LogLevel;
use crate::logging::LoggingSetup;
use crate::tests::support::CaptureBuffer;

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
            let got = RuntimeBlock::run_case(GateVerdict::judge_jobs(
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
        let logging = LoggingSetup::with_level(LogLevel::Warn);
        let subscriber = logging.build_subscriber(std::io::sink, seen.clone());
        tracing::subscriber::with_default(subscriber, || {
            let concluded = verdict.clone().conclude_gate();
            let failed = concluded.err().map(|error| error.to_string());
            assert_eq!(
                failed,
                (verdict.to_outcome() == VerdictOutcome::Fail)
                    .then(|| format!("the gate failed: {verdict}"))
            );
        });
        let text = seen.written_text();
        match verdict.to_outcome() {
            VerdictOutcome::Pass => {
                assert!(text.starts_with("::notice title=Gate passed::"));
                assert_eq!(text.matches('\n').count(), 1, "{text:?}");
            }
            VerdictOutcome::Fail => assert!(text.is_empty(), "{text:?}"),
        }
    });
}

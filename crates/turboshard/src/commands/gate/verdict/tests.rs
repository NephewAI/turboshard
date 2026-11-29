//! Properties of the rules and of concluding a verdict.

use std::sync::atomic::{AtomicUsize, Ordering};

use bolero::check;

use super::*;
use crate::commands::gate::tests::support::{Jobs, expected_verdict};
use crate::commands::tests::support::annotated::AnnotationCapture;
use crate::commands::tests::support::mock::RuntimeBlock;

#[test]
fn the_rules_pass_all_green_then_fail_on_a_failure_then_ask_about_a_cancel() {
    check!()
        .with_type::<(Jobs, NewerRun)>()
        .exhaustive()
        .for_each(|&(jobs, newer)| {
            let (plan, first, second, third) = jobs;
            let results = JobResults(vec![first, second, third, plan]);
            let asked = AtomicUsize::new(0);
            let lookup = async || {
                asked.fetch_add(1, Ordering::Relaxed);
                Ok(newer)
            };
            let got = RuntimeBlock::run_case(Verdict::judge_jobs(
                &results, plan, lookup,
            ));
            let (wanted, asks) = expected_verdict(jobs, newer);
            assert_eq!(got.ok().and_then(Result::ok), Some(wanted));
            assert_eq!(asked.load(Ordering::Relaxed), usize::from(asks));
        });
}

#[test]
fn a_pass_is_one_notice_and_a_fail_an_error_carrying_its_reason() {
    check!().with_type::<Verdict>().for_each(|verdict| {
        let text = AnnotationCapture::capture_annotations(|| {
            let concluded = verdict.clone().conclude();
            let failed = concluded.err().map(|error| error.to_string());
            assert_eq!(
                failed,
                (verdict.outcome() == Outcome::Fail)
                    .then(|| format!("the gate failed: {verdict}"))
            );
        });
        match verdict.outcome() {
            Outcome::Pass => {
                assert!(text.starts_with("::notice title=Gate passed::"));
                assert_eq!(text.matches('\n').count(), 1, "{text:?}");
            }
            Outcome::Fail => assert!(text.is_empty(), "{text:?}"),
        }
    });
}

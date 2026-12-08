//! Properties of the gate's failure summary and newer-run lookup.

mod gate_summary_cases;
mod reported;

use std::collections::BTreeSet;

use bolero::check;
use bolero_generator::produce;

use self::gate_summary_cases::{
    CaseError, RunFixture, RunListing, StepFixture, judge_cancelled_jobs,
};
use crate::commands::commands_tests::command_cases::mock::MockCase;
use crate::commands::gate::JobCount;
use crate::commands::gate::verdict::GateVerdict;

#[test]
fn the_failure_summary_names_exactly_the_stored_failed_tasks() {
    check!()
        .with_type::<RunFixture>()
        .with_iterations(12)
        .for_each(RunFixture::check_explanation);
}

#[test]
fn a_cancelled_run_passes_only_when_a_newer_run_exists() {
    let cases = (
        produce::<BTreeSet<u16>>()
            .with()
            .len(0usize..=4)
            .values(0..8u16),
        0..8u16,
    );
    check!()
        .with_generator(cases)
        .with_iterations(100)
        .for_each(|(ids, this)| {
            let step = StepFixture::open_step(MockCase::open_mock_case())?;
            let ids: Vec<u16> = ids.iter().copied().collect();
            let mut listing = RunListing(&step).serve_listing(&ids);
            let mut more = RunListing(&step).pull_request_variables();
            more.push(("GITHUB_RUN_ID", u64::from(*this).to_string()));
            let environment = step.build_step_environment(&more)?;
            let verdict = judge_cancelled_jobs(&environment)?;
            let jobs = JobCount(2);
            let wanted = if ids.iter().any(|id| id > this) {
                GateVerdict::Replaced(jobs)
            } else {
                GateVerdict::CancelledWithNoNewerRun(jobs)
            };
            assert_eq!(verdict, wanted);
            assert_eq!(listing.calls(), 1);
            listing.delete();
            Ok::<(), CaseError>(())
        });
}

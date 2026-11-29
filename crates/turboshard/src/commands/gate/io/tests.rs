//! Properties of the gate's I/O.

mod reported;
mod support;

use std::collections::BTreeSet;

use bolero::check;
use bolero_generator::produce;

use self::support::{
    CaseError, RunFixture, RunListing, StepFixture, judge_cancelled_jobs,
};
use super::*;
use crate::commands::gate::{GateVerdict, JobCount};
use crate::commands::tests::support::mock::MockCase;
use crate::tests::support::{CaseBudget, CaseCount};

/// How many runs the stored-state property reads.
static STORED: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

#[test]
fn the_failure_summary_names_exactly_the_stored_failed_tasks() {
    check!().with_type::<RunFixture>().for_each(|run| {
        if STORED.spend_case() {
            run.check_explanation()
        } else {
            Ok(())
        }
    });
}

/// How many cases the property below runs.
static CANCELS: CaseBudget = CaseBudget::with_cases(CaseCount::PLENTY);

#[test]
fn a_cancelled_run_passes_only_when_a_newer_run_exists() {
    let cases = (
        produce::<BTreeSet<u16>>()
            .with()
            .len(0usize..=4)
            .values(0..8u16),
        0..8u16,
    );
    check!().with_generator(cases).for_each(|(ids, this)| {
        if CANCELS.spend_case() {
            let step = StepFixture::open_step(MockCase::open_mock_case())?;
            let ids: Vec<u16> = ids.iter().copied().collect();
            let mut listing = RunListing(&step).serve_listing(&ids);
            let mut more = RunListing(&step).pull_request_variables();
            more.push(("GITHUB_RUN_ID", u64::from(*this).to_string()));
            let environment = step.build_step_environment(&more)?;
            let verdict = judge_cancelled_jobs(GateIo::new(&environment))?;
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
        } else {
            Ok(())
        }
    });
}

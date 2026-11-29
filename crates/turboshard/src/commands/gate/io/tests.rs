//! Properties of the gate's I/O.

mod reported;
mod support;

use std::collections::BTreeSet;

use bolero::check;
use bolero_generator::produce;

use self::support::{CaseError, Listing, Run, Step, cancelled_verdict};
use super::*;
use crate::commands::gate::{JobCount, Verdict};
use crate::commands::tests::support::mock::MockCase;
use crate::tests::support::{CaseBudget, CaseCount};

/// How many runs the stored-state property reads.
static STORED: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

#[test]
fn the_failure_summary_names_exactly_the_stored_failed_tasks() {
    check!().with_type::<Run>().for_each(|run| {
        if !STORED.spend_case() {
            return Ok(());
        }
        run.explained()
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
        if !CANCELS.spend_case() {
            return Ok(());
        }
        let step = Step::open(MockCase::open_mock_case())?;
        let ids: Vec<u16> = ids.iter().copied().collect();
        let mut listing = Listing(&step).serve(&ids);
        let mut more = Listing(&step).pull_request();
        more.push(("GITHUB_RUN_ID", u64::from(*this).to_string()));
        let environment = step.environment(&more)?;
        let verdict = cancelled_verdict(GateIo::new(&environment))?;
        let jobs = JobCount(2);
        let wanted = if ids.iter().any(|id| id > this) {
            Verdict::Replaced(jobs)
        } else {
            Verdict::CancelledWithNoNewerRun(jobs)
        };
        assert_eq!(verdict, wanted);
        assert_eq!(listing.calls(), 1);
        listing.delete();
        Ok::<(), CaseError>(())
    });
}

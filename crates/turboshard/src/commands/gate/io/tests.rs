//! Properties of the gate's I/O.

mod reported;
mod support;

use crate::tests::support::{Budget, Cases};
use std::collections::{BTreeMap, BTreeSet};

use bolero::check;
use bolero_generator::produce;

use self::support::{CaseError, Listing, Run, Step};
use super::*;
use crate::commands::gate::{Cancelled, JobCount, NewerRun, Outcome};
use crate::commands::tests::support::mock::Case;

/// How many runs the stored-state property reads.
static STORED: Budget = Budget::of(Cases::SOME);

#[test]
fn the_failure_summary_names_exactly_the_stored_failed_tasks() {
    check!().with_type::<Run>().for_each(|run| {
        if !STORED.spend() {
            return Ok(());
        }
        run.explained()
    });
}

/// How many cases the property below runs.
static CANCELS: Budget = Budget::of(Cases::PLENTY);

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
        if !CANCELS.spend() {
            return Ok(());
        }
        let step = Step::open(Case::open())?;
        let ids: Vec<u16> = ids.iter().copied().collect();
        let mut listing = Listing(&step).serve(&ids);
        let mut more = Listing(&step).pull_request();
        more.push(("GITHUB_RUN_ID", u64::from(*this).to_string()));
        let environment = step.environment(&more)?;
        let cancelled = Decision::Cancelled(Cancelled(JobCount(2)));
        let verdict = GateIo::new(&environment).verdict(cancelled)?;
        let newer = ids.iter().any(|id| id > this);
        let wanted = if newer { Outcome::Pass } else { Outcome::Fail };
        assert_eq!(verdict.outcome, wanted);
        assert_eq!(listing.calls(), 1);
        listing.delete();
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_decision_the_rules_settled_needs_no_io() {
    check!().with_type::<Verdict>().for_each(|verdict| {
        let environment = Environment::from_pairs(BTreeMap::new());
        let settled = Decision::Settled(verdict.clone());
        let got = environment
            .map_err(|_| ())
            .and_then(|env| GateIo::new(&env).verdict(settled).map_err(|_| ()));
        assert_eq!(got.ok().as_ref(), Some(verdict));
    });
}

#[test]
fn a_newer_run_is_a_value_of_the_decision_not_of_the_listing() {
    check!().with_type::<NewerRun>().for_each(|newer| {
        let cancelled = Cancelled(JobCount(1)).judge(*newer);
        let pass = cancelled.outcome == Outcome::Pass;
        assert_eq!(pass, *newer == NewerRun::Exists);
    });
}

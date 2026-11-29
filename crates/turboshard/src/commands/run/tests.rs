//! Properties of `command: run` over generated workspaces.

mod broken;
mod hosted;
pub(super) mod support;

use crate::tests::support::CaseCount;
use bolero::check;

use self::support::{
    Answer, CaseBudget, CaseError, Edit, Event, GeneratedRepo, Scenarios,
};

/// Failure runs.
static FAILURES: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);
/// Drift runs.
static DRIFT: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);
/// Setup runs.
static SETUPS: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

#[test]
fn whatever_subset_of_tasks_fails_run_exits_1_and_lists_them() {
    check!().with_type::<GeneratedRepo>().for_each(|repo| {
        if !FAILURES.spend_case() {
            return Ok(());
        }
        Scenarios(repo).hosted_step_variables(Event::Unlisted, Answer::Accepted)
    });
}

#[test]
fn an_edit_to_a_planned_input_fails_the_shard_with_exit_4() {
    let cases = check!().with_type::<(GeneratedRepo, Edit)>();
    cases.for_each(|(repo, edit)| {
        if !DRIFT.spend_case() {
            return Ok::<(), CaseError>(());
        }
        Scenarios(repo).drift(*edit)
    });
}

#[test]
fn a_failed_setup_fails_only_the_tasks_that_need_it() {
    check!().with_type::<GeneratedRepo>().for_each(|repo| {
        if !SETUPS.spend_case() {
            return Ok(());
        }
        Scenarios(repo).setups()
    });
}

//! Properties of `command: run` over generated workspaces.

mod broken;
mod hosted;
pub(super) mod support;

use crate::tests::support::Cases;
use bolero::check;

use self::support::{
    Answer, Budget, CaseError, Edit, Event, GeneratedRepo, Scenarios,
};

/// Failure runs.
static FAILURES: Budget = Budget::of(Cases::SOME);
/// Drift runs.
static DRIFT: Budget = Budget::of(Cases::SOME);
/// Setup runs.
static SETUPS: Budget = Budget::of(Cases::SOME);

#[test]
fn whatever_subset_of_tasks_fails_run_exits_1_and_lists_them() {
    check!().with_type::<GeneratedRepo>().for_each(|repo| {
        if !FAILURES.spend() {
            return Ok(());
        }
        Scenarios(repo).hosted(Event::Unlisted, Answer::Accepted)
    });
}

#[test]
fn an_edit_to_a_planned_input_fails_the_shard_with_exit_4() {
    let cases = check!().with_type::<(GeneratedRepo, Edit)>();
    cases.for_each(|(repo, edit)| {
        if !DRIFT.spend() {
            return Ok::<(), CaseError>(());
        }
        Scenarios(repo).drift(*edit)
    });
}

#[test]
fn a_failed_setup_fails_only_the_tasks_that_need_it() {
    check!().with_type::<GeneratedRepo>().for_each(|repo| {
        if !SETUPS.spend() {
            return Ok(());
        }
        Scenarios(repo).setups()
    });
}

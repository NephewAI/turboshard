//! Properties of `command: run` over generated workspaces.

mod broken;
mod hosted;
pub(super) mod support;

use bolero::check;

use self::support::{
    CancelAnswer, CaseBudget, FileEdit, GeneratedRepo, RunEvent, RunScenarios,
};

/// Failure runs.
static FAILURES: CaseBudget = CaseBudget::with_some_cases();
/// Drift runs.
static DRIFT: CaseBudget = CaseBudget::with_some_cases();
/// Setup runs.
static SETUPS: CaseBudget = CaseBudget::with_some_cases();

#[test]
fn whatever_subset_of_tasks_fails_run_exits_1_and_lists_them() {
    check!().with_type::<GeneratedRepo>().for_each(|repo| {
        if FAILURES.spend_case() {
            RunScenarios(repo)
                .run_hosted(RunEvent::Unlisted, CancelAnswer::Accepted)
        } else {
            Ok(())
        }
    });
}

#[test]
fn an_edit_to_a_planned_input_fails_the_shard_with_exit_4() {
    let cases = check!().with_type::<(GeneratedRepo, FileEdit)>();
    cases.for_each(|(repo, edit)| {
        if DRIFT.spend_case() {
            RunScenarios(repo).run_after_edit(*edit)
        } else {
            Ok(())
        }
    });
}

#[test]
fn a_failed_setup_fails_only_the_tasks_that_need_it_unless_the_pool_has_it() {
    check!()
        .with_type::<(GeneratedRepo, bool)>()
        .for_each(|(repo, has)| {
            if SETUPS.spend_case() {
                RunScenarios(repo).run_failing_setup(*has)
            } else {
                Ok(())
            }
        });
}

//! Properties of the run command over generated workspaces.

mod broken;
pub(crate) mod helpers;
mod hosted;

use bolero::check;

use self::helpers::run_workspaces::{
    CancelAnswer, FileEdit, GeneratedRepo, RunEvent, RunScenarios,
};

#[test]
fn whatever_subset_of_tasks_fails_run_exits_1_and_lists_them() {
    check!()
        .with_type::<GeneratedRepo>()
        .with_iterations(12)
        .for_each(|repo| {
            RunScenarios(repo)
                .run_hosted(RunEvent::Unlisted, CancelAnswer::Accepted)
        });
}

#[test]
fn an_edit_to_a_planned_input_fails_the_shard_with_exit_4() {
    let cases = check!().with_type::<(GeneratedRepo, FileEdit)>();
    cases
        .with_iterations(12)
        .for_each(|(repo, edit)| RunScenarios(repo).run_after_edit(*edit));
}

#[test]
fn a_failed_setup_fails_only_the_tasks_that_need_it_unless_the_pool_has_it() {
    check!()
        .with_type::<(GeneratedRepo, bool)>()
        .with_iterations(12)
        .for_each(|(repo, has)| RunScenarios(repo).run_failing_setup(*has));
}

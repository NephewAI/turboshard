//! Properties of the run command when it cannot finish, and the exit each
//! failure takes.

use bolero::check;

use super::helpers::run_workspaces::{
    BrokenFile, CaseError, CheckOutcome, GeneratedRepo, RunScenarios,
};

#[test]
fn a_run_that_cant_finish_fails_with_the_exit_of_what_broke() {
    check!()
        .exhaustive()
        .with_type::<BrokenFile>()
        .for_each(|broken| {
            let repo = GeneratedRepo::single_package(CheckOutcome::Pass);
            RunScenarios(&repo).run_with_broken_file(*broken)?;
            Ok::<(), CaseError>(())
        });
}

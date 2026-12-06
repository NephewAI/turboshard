//! A plan that cannot run.

use bolero::check;

use super::support::{CaseError, CommandRunCase};
use crate::commands::ChosenCommand;
use crate::commands::tests::support::mock::run_case_on_runtime;

#[test]
fn a_plan_that_cannot_run_is_reported_as_a_diagnostic() {
    check!()
        .with_type::<CommandRunCase>()
        .with_iterations(8)
        .for_each(|run| {
            let directory = tempfile::tempdir()?;
            let mut run = run.clone();
            run.command = Some("plan".to_owned());
            let environment = run.build_environment(Some(directory.path()))?;
            let command = ChosenCommand::try_from(&environment)?;
            let failed =
                run_case_on_runtime(command.run_command(&environment))?;
            assert!(failed.is_err());
            Ok::<(), CaseError>(())
        });
}

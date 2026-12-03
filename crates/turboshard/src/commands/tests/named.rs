//! The commands the input names, read and run.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::support::{CaseError, CommandRunCase};
use crate::commands::ChosenCommand;
use crate::commands::tests::support::mock::run_case_on_runtime;

/// A command whose inputs have defaults.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum DefaultedCommand {
    /// `plan`.
    Plan,
    /// `install`.
    Install,
}

impl DefaultedCommand {
    /// The input's text.
    const fn input_text(self) -> &'static str {
        match self {
            Self::Plan => "plan",
            Self::Install => "install",
        }
    }
}

#[test]
fn a_named_command_is_read_and_fails_without_the_runners_files() {
    check!()
        .with_type::<(CommandRunCase, DefaultedCommand)>()
        .with_iterations(8)
        .for_each(|(run, named)| {
            let mut run = run.clone();
            run.command = Some(named.input_text().to_owned());
            let environment = run.build_environment(None)?;
            let command = ChosenCommand::from_inputs(&environment)?;
            let read = matches!(
                (&command, named),
                (ChosenCommand::Plan(_), DefaultedCommand::Plan)
                    | (ChosenCommand::Install, DefaultedCommand::Install)
            );
            assert!(read);
            assert!(
                run_case_on_runtime(command.run_command(&environment))?
                    .is_err()
            );
            Ok::<(), CaseError>(())
        });
}

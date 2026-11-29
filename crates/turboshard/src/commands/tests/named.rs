//! The commands the input names, read and run.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::support::{CaseError, Run};
use crate::commands::Command;
use crate::commands::tests::support::mock::Block;

/// A command whose inputs have defaults.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Named {
    /// `plan`.
    Plan,
    /// `install`.
    Install,
}

impl Named {
    /// The input's text.
    const fn text(self) -> &'static str {
        match self {
            Self::Plan => "plan",
            Self::Install => "install",
        }
    }
}

#[test]
fn a_named_command_is_read_and_fails_without_the_runners_files() {
    check!()
        .with_type::<(Run, Named)>()
        .with_iterations(8)
        .for_each(|(run, named)| {
            let mut run = run.clone();
            run.command = Some(named.text().to_owned());
            let environment = run.environment(None)?;
            let command = Command::from_inputs(&environment)?;
            let read = matches!(
                (&command, named),
                (Command::Plan(_), Named::Plan)
                    | (Command::Install, Named::Install)
            );
            assert!(read);
            assert!(Block::on(command.dispatch(&environment))?.is_err());
            Ok::<(), CaseError>(())
        });
}

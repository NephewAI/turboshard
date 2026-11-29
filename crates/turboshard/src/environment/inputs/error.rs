//! Why an input didn't read.

use super::InputValue;

/// An input that doesn't read, or a command that doesn't exist.
#[derive(Debug, thiserror::Error)]
pub enum InputError {
    /// An input's value doesn't parse into its field.
    #[error("the action's inputs don't parse: {0}")]
    Invalid(#[from] envy::Error),
    /// The `command` input is empty or absent.
    #[error("no `command` input: set `command:` to plan, run, gate or install")]
    NoCommand,
    /// The `command` input names no command.
    #[error(
        "unknown command `{given}`: set `command:` to plan, run, gate or \\
         install"
    )]
    UnknownCommand {
        /// What the input held.
        given: InputValue,
    },
}

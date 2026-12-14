//! The error type for a missing, unparsable or unknown environment value.

use itertools::Itertools;

/// # Environment Error
///
/// The ways that reading the process environment and the action's inputs can
/// fail.
#[derive(Debug, thiserror::Error)]
pub enum EnvironmentError {
    /// Variables that the GitHub runner always sets on a step are missing.
    #[error(
        "{} must be set by the GitHub runner, on every step",
        .names.iter().join(", ")
    )]
    Missing {
        /// The names of the variables that are unset.
        names: Vec<String>,
    },
    /// The process did not start as a GitHub action, because `GITHUB_ACTIONS`
    /// is not `true`.
    #[error(
        "turboshard runs only as its GitHub action, where GITHUB_ACTIONS is \
         true"
    )]
    NotAction,
    /// An input's value does not parse into the field that receives it.
    #[error("the action's inputs don't parse; check each input's value")]
    Inputs(#[from] envy::Error),
    /// The `command` input is empty or absent.
    #[error("no `command` input: set `command:` to plan, run, gate or install")]
    NoCommand,
    /// The `command` input names a command that does not exist.
    #[error(
        "unknown command `{given}`: set `command:` to plan, run, gate or \
         install"
    )]
    UnknownCommand {
        /// The text that the `command` input held.
        given: String,
    },
    /// The launcher did not pass its Node and action directory.
    #[error(
        "TURBOSHARD_NODE and TURBOSHARD_ACTION_DIR must be set by the \
         action's launcher"
    )]
    NoLauncher,
    /// A variable that should hold a number, a level or a name from a list
    /// holds something else.
    #[error("{name} is `{value}`, which doesn't parse: {reason}")]
    Invalid {
        /// The name of the variable.
        name: String,
        /// The text that the variable holds.
        value: String,
        /// The parser's reason for refusing the text.
        reason: String,
    },
}

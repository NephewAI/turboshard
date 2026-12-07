//! A variable that is missing or doesn't parse.

use itertools::Itertools;

/// A variable that is missing or that doesn't parse.
#[derive(Debug, thiserror::Error)]
pub enum EnvironmentError {
    /// The runner always sets these on a step, so they are missing.
    #[error(
        "{} must be set by the GitHub runner, on every step",
        .names.iter().join(", ")
    )]
    Missing {
        /// Each variable that is unset.
        names: Vec<String>,
    },
    /// Not started by its GitHub action, so `GITHUB_ACTIONS` isn't `true`.
    #[error(
        "turboshard runs only as its GitHub action, where GITHUB_ACTIONS is \
         true"
    )]
    NotAction,
    /// ghactions couldn't read the action's inputs.
    #[error("couldn't read the action's inputs")]
    Action(#[from] ghactions::ActionsError),
    /// An input's value doesn't parse into its field.
    #[error("the action's inputs don't parse; check each input's value")]
    Inputs(#[from] envy::Error),
    /// The `command` input is empty or absent.
    #[error("no `command` input: set `command:` to plan, run, gate or install")]
    NoCommand,
    /// The `command` input names no command.
    #[error(
        "unknown command `{given}`: set `command:` to plan, run, gate or \
         install"
    )]
    UnknownCommand {
        /// What the input held.
        given: String,
    },
    /// A value that should be a number, a level or a name from a list.
    #[error("{name} is `{value}`, which doesn't parse: {reason}")]
    Invalid {
        /// The variable.
        name: String,
        /// What it holds.
        value: String,
        /// Why it was refused.
        reason: String,
    },
}

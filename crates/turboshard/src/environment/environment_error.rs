//! A variable that is missing or doesn't parse.

use itertools::Itertools;

/// What a value should have been, from a parse that refused it.
#[derive(Debug, thiserror::Error)]
#[error("expected {0}")]
pub struct ExpectedValueError(pub(super) &'static str);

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

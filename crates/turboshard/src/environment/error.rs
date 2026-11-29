//! A variable that is missing or doesn't parse.

use std::fmt;

/// What a value should have been, from a parse that refused it.
#[derive(Debug, thiserror::Error)]
#[error("expected {0}")]
pub struct ExpectedDescription(pub(super) &'static str);

/// The variables that are missing from a GitHub runner, in the order checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarNames(pub Vec<String>);

/// A variable that is missing or that doesn't parse.
#[derive(Debug, thiserror::Error)]
pub enum EnvironmentError {
    /// The runner always sets these on a step, so they are missing.
    #[error("{names} must be set by the GitHub runner, on every step")]
    Missing {
        /// Each variable that is unset.
        names: VarNames,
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

impl fmt::Display for VarNames {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<&str> = self.0.iter().map(AsRef::as_ref).collect();
        f.write_str(&names.join(", "))
    }
}

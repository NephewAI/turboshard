//! A variable that is missing or doesn't parse.

use std::fmt;

use super::{Reason, VarName, VarValue};
use crate::exit::{Classified, Exit};

/// What a value should have been, from a parse that refused it.
#[derive(Debug, thiserror::Error)]
#[error("expected {0}")]
pub struct Expected(pub(super) &'static str);

/// The variables that are missing from a GitHub runner, in the order checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarNames(pub Vec<VarName>);

/// A variable that is missing or that doesn't parse.
#[derive(Debug, thiserror::Error)]
pub enum EnvironmentError {
    /// The runner always sets these, so this isn't a GitHub Actions step.
    #[error(
        "{names} must be set on a GitHub runner; run turboshard as a step of \\
         an action, or unset GITHUB_ACTIONS"
    )]
    Missing {
        /// Each variable that is unset.
        names: VarNames,
    },
    /// ghactions couldn't read the action's inputs.
    #[error("couldn't read the action's inputs")]
    Action(#[from] ghactions::ActionsError),
    /// A value that should be a number, a level or a name from a list.
    #[error("{name} is `{value}`, which doesn't parse: {reason}")]
    Invalid {
        /// The variable.
        name: VarName,
        /// What it holds.
        value: VarValue,
        /// Why it was refused.
        reason: Reason,
    },
}

impl fmt::Display for VarNames {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<&str> = self.0.iter().map(AsRef::as_ref).collect();
        f.write_str(&names.join(", "))
    }
}

impl Classified for EnvironmentError {
    fn exit(&self) -> Exit {
        Exit::Config
    }
}

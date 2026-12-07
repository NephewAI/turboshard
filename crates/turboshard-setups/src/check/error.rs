//! This module holds the error for one problem placed in a setup and the list
//! of all such errors.

use std::fmt;

use turboshard_plan::CapName;

use crate::InvalidSetupError;

/// # Setup Check Error
///
/// A problem found in one setup, at one step when the problem belongs to a
/// step.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("setup `{capability}`{}: {problem}", Self::step_clause(step.as_ref()))]
pub struct CheckError {
    /// The capability whose setup holds the problem.
    pub capability: CapName,
    /// The step, or the action and step, where the problem is. It is `None`
    /// when the problem concerns the whole setup.
    pub step: Option<String>,
    /// The problem itself.
    pub problem: InvalidSetupError,
}

/// # Setup Check Error List
///
/// Every problem the static checks found across all setups.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub struct CheckErrors(pub Vec<CheckError>);

impl fmt::Display for CheckErrors {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (n, error) in self.0.iter().enumerate() {
            if n > 0 {
                writeln!(out)?;
            }
            write!(out, "{error}")?;
        }
        Ok(())
    }
}

impl CheckError {
    /// Formats the step as an error message names it, with its leading comma,
    /// or as an empty string when there is no step.
    fn step_clause(step: Option<&String>) -> String {
        step.map_or_else(String::new, |step| format!(", step `{step}`"))
    }
}

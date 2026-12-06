//! A problem placed in a setup, and the list of them.

use std::fmt;

use turboshard_plan::CapName;

use super::invalid_setup_error::InvalidSetupError;

/// A problem in one setup, at one step when it has one.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("setup `{capability}`{}: {problem}", Self::step_clause(step.as_ref()))]
pub struct CheckError {
    /// The capability whose setup it is.
    pub capability: CapName,
    /// The step, or the action and step.
    pub step: Option<String>,
    /// What is wrong.
    pub problem: InvalidSetupError,
}

/// Every problem the checks found.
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
    /// The step as a message names it, with its leading comma.
    fn step_clause(step: Option<&String>) -> String {
        step.map_or_else(String::new, |step| format!(", step `{step}`"))
    }

}

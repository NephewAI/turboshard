//! A problem placed in a setup, and the list of them.

use std::fmt;

use turboshard_plan::CapName;

use super::problem::SetupProblem;
use turboshard_config::ActionRefError;

/// A problem in one setup, at one step when it has one.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("setup `{capability}`{}: {problem}", Self::at(step.as_ref()))]
pub struct CheckError {
    /// The capability whose setup it is.
    pub capability: CapName,
    /// The step, or the action and step.
    pub step: Option<String>,
    /// What is wrong.
    pub problem: SetupProblem,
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
    fn at(step: Option<&String>) -> String {
        step.map_or_else(String::new, |step| format!(", step `{step}`"))
    }

    /// What to change, when there is one thing to say.
    #[must_use]
    pub fn suggestion(&self) -> Option<String> {
        let text = match &self.problem {
            SetupProblem::Unavailable { context } => format!(
                "{context} reach an action only through env: set NAME \
                 in the run step's env, then read ${{{{ env.NAME }}}}"
            ),
            SetupProblem::Reference(
                ActionRefError::NotASha { .. }
                | ActionRefError::Unpinned { .. },
            ) => "pin the action to a full 40-digit commit SHA".to_owned(),
            SetupProblem::Docker { .. } => {
                "use a composite or node action instead".to_owned()
            }
            SetupProblem::Cycle { .. } => {
                "remove an `after` or a read of another setup's step output"
                    .to_owned()
            }
            _ => return None,
        };
        Some(text)
    }
}

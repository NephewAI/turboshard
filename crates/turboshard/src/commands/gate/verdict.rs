//! The gate's final word.

use bolero_generator::TypeGenerator;

use super::error::GateError;
use super::reason::Reason;
use crate::logging::NOTICE_TARGET;

/// Whether the run passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Outcome {
    /// The required check goes green.
    Pass,
    /// The required check goes red.
    Fail,
}

/// The gate's final word.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Verdict {
    /// Pass or fail.
    pub outcome: Outcome,
    /// Why.
    pub reason: Reason,
}

/// The line logged for a gate that passed, a notice.
struct Passed<'a>(&'a Reason);

impl Passed<'_> {
    /// Logs it where it shows by default.
    fn log(&self) {
        let reason = self.0;
        let title = "Gate passed";
        tracing::info!(target: NOTICE_TARGET, title, "{reason}");
    }
}

impl Verdict {
    /// A verdict of this outcome and reason.
    pub(super) const fn new(outcome: Outcome, reason: Reason) -> Self {
        Self { outcome, reason }
    }

    /// Logs a pass as a notice; a fail is an error carrying its reason.
    pub(super) fn conclude(self) -> Result<(), GateError> {
        match self.outcome {
            Outcome::Pass => {
                Passed(&self.reason).log();
                Ok(())
            }
            Outcome::Fail => Err(GateError::Failed(self.reason)),
        }
    }
}

#[cfg(test)]
mod tests;

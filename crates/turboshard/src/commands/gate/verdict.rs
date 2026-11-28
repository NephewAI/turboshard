//! The gate's final word.

use bolero_generator::TypeGenerator;

use super::reason::Reason;
use crate::exit::Exit;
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

/// The line logged for a gate that failed, an error.
struct Refused<'a>(&'a Reason);

impl Passed<'_> {
    /// Logs it where it shows by default.
    fn log(&self) {
        let reason = self.0;
        let title = "Gate passed";
        tracing::info!(target: NOTICE_TARGET, title, "{reason}");
    }
}

impl Refused<'_> {
    /// Logs it as an error.
    fn log(&self) {
        let reason = self.0;
        tracing::error!(title = "Gate failed", "{reason}");
    }
}

impl Outcome {
    /// The exit code of a gate with this outcome.
    #[must_use]
    pub const fn exit(self) -> Exit {
        match self {
            Self::Pass => Exit::Success,
            Self::Fail => Exit::TaskFailed,
        }
    }
}

impl Verdict {
    /// A verdict of this outcome and reason.
    pub(super) const fn new(outcome: Outcome, reason: Reason) -> Self {
        Self { outcome, reason }
    }

    /// Logs the verdict: a pass as a notice, a fail as an error.
    pub(super) fn announce(&self) {
        match self.outcome {
            Outcome::Pass => Passed(&self.reason).log(),
            Outcome::Fail => Refused(&self.reason).log(),
        }
    }
}

#[cfg(test)]
mod tests;

//! What the gate knows after its rules.

use bolero_generator::TypeGenerator;

use super::reason::Reason;
use super::results::JobCount;
use super::verdict::{Outcome, Verdict};
use crate::actions::protocol::Message;
use crate::commands::CommandError;

/// Jobs that failed: the gate fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub struct Failed(pub JobCount);

/// Jobs cancelled with nothing failed: pass only if a newer run replaced this.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub struct Cancelled(pub JobCount);

/// Whether a newer run of the same workflow, event and branch exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum NewerRun {
    /// A concurrency group replaced this run.
    Exists,
    /// Nothing replaced it.
    Absent,
}

/// What the gate knows after its rules, and what it still needs to ask.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum Decision {
    /// The rules settled it with no I/O.
    Settled(Verdict),
    /// A job failed.
    Failure(Failed),
    /// Only cancelled jobs; ask GitHub for a newer run.
    Cancelled(Cancelled),
}

impl Failed {
    /// The verdict: fail, naming how many jobs.
    #[must_use]
    pub const fn verdict(self) -> Verdict {
        Verdict::new(Outcome::Fail, Reason::JobsFailed(self.0))
    }
}

impl Cancelled {
    /// The verdict once GitHub has said whether a newer run replaced this one.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::commands::{Cancelled, JobCount, NewerRun, Outcome};
    ///
    /// let cancelled = Cancelled(JobCount(1));
    /// assert_eq!(cancelled.judge(NewerRun::Exists).outcome, Outcome::Pass);
    /// assert_eq!(cancelled.judge(NewerRun::Absent).outcome, Outcome::Fail);
    /// ```
    #[must_use]
    pub const fn judge(self, newer: NewerRun) -> Verdict {
        match newer {
            NewerRun::Exists => {
                Verdict::new(Outcome::Pass, Reason::Replaced(self.0))
            }
            NewerRun::Absent => Verdict::new(
                Outcome::Fail,
                Reason::CancelledWithNoNewerRun(self.0),
            ),
        }
    }
}

impl Decision {
    /// The verdict, or the not-built error for asking GitHub about a newer run.
    pub fn settle(self) -> Result<Verdict, CommandError> {
        match self {
            Self::Settled(verdict) => Ok(verdict),
            Self::Failure(failed) => Ok(failed.verdict()),
            Self::Cancelled(_) => Err(CommandError::NotBuilt {
                what: Message::from(
                    "asking GitHub whether a newer run replaced this one",
                ),
            }),
        }
    }
}

#[cfg(test)]
mod tests;

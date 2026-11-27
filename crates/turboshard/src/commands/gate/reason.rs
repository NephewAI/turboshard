//! Why the gate decided as it did.

use std::fmt::{self, Display};

use bolero_generator::TypeGenerator;

use super::results::JobCount;
use super::results::JobResult;
use crate::actions::protocol::Message;

/// Why the gate decided as it did.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum Reason {
    /// The `pass` or `fail` input said so.
    Requested(Message),
    /// The plan job succeeded and every other job succeeded or was skipped.
    AllSucceeded,
    /// This many jobs failed.
    JobsFailed(JobCount),
    /// This many jobs were cancelled, and a newer run replaced this one.
    Replaced(JobCount),
    /// This many jobs were cancelled, and no newer run exists.
    CancelledWithNoNewerRun(JobCount),
    /// Nothing failed or was cancelled, yet the plan job didn't succeed.
    PlanDidNotRun {
        /// How the plan job ended.
        result: JobResult,
    },
}

impl Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Requested(message) => message.fmt(f),
            Self::AllSucceeded => {
                f.write_str("every job succeeded or was skipped")
            }
            Self::JobsFailed(jobs) => write!(f, "failed: {jobs}"),
            Self::Replaced(jobs) => {
                write!(f, "cancelled ({jobs}), replaced by a newer run")
            }
            Self::CancelledWithNoNewerRun(jobs) => {
                write!(
                    f,
                    "cancelled ({jobs}), and no newer run replaced this one"
                )
            }
            Self::PlanDidNotRun { result } => {
                write!(f, "the plan job didn't succeed: it was {result}")
            }
        }
    }
}

#[cfg(test)]
mod tests;

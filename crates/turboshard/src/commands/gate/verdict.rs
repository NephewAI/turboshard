//! The gate verdict, its pass or fail outcome, and the rules that choose a
//! verdict from job results.

use std::fmt::{self, Display};

use bolero_generator::TypeGenerator;

use super::error::GateError;
use super::job_results::{JobCount, JobResult, JobResults};
use crate::logging::NOTICE_TARGET;

/// # Verdict Outcome
///
/// Whether the gate lets the required check pass or fail the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum VerdictOutcome {
    /// The required check goes green.
    Pass,
    /// The required check goes red.
    Fail,
}

/// # Newer Run Presence
///
/// Whether a newer run of the same workflow, event and branch exists on GitHub.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum NewerRun {
    /// A newer run exists, so a concurrency group replaced this run.
    Exists,
    /// No newer run exists.
    Absent,
}

/// # Gate Verdict
///
/// The final word of the gate on a run, together with the reason for it.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum GateVerdict {
    /// The `pass` or `fail` input asked for this outcome and gave this message.
    Requested(VerdictOutcome, String),
    /// The plan job succeeded and every other job succeeded or was skipped.
    AllSucceeded,
    /// This many jobs failed.
    JobsFailed(JobCount),
    /// This many jobs were cancelled, and a newer run replaced this one.
    Replaced(JobCount),
    /// This many jobs were cancelled, and no newer run exists.
    CancelledWithNoNewerRun(JobCount),
    /// No job failed or was cancelled, yet the plan job did not succeed.
    PlanDidNotRun(JobResult),
}

impl GateVerdict {
    /// # Judge Jobs
    ///
    /// Picks the verdict from the job results once `fail` and `pass` are unset.
    /// Only a cancelled job calls `newer` to find out whether a newer run
    /// exists.
    pub async fn judge_jobs(
        results: &JobResults,
        plan: JobResult,
        newer: impl AsyncFnOnce() -> eyre::Result<NewerRun>,
    ) -> eyre::Result<Self> {
        let (failed, cancelled) = (
            results.count_jobs_ended_with(JobResult::Failure),
            results.count_jobs_ended_with(JobResult::Cancelled),
        );
        let green = results.0.iter().all(|each| each.keeps_green());
        Ok(if plan == JobResult::Success && green {
            Self::AllSucceeded
        } else if failed.0 > 0 {
            Self::JobsFailed(failed)
        } else if cancelled.0 > 0 {
            match newer().await? {
                NewerRun::Exists => Self::Replaced(cancelled),
                NewerRun::Absent => Self::CancelledWithNoNewerRun(cancelled),
            }
        } else {
            Self::PlanDidNotRun(plan)
        })
    }

    /// Logs a passing verdict as a notice and turns a failing verdict into an
    /// error that carries its reason.
    pub(super) fn conclude_gate(self) -> Result<(), GateError> {
        match VerdictOutcome::from(&self) {
            VerdictOutcome::Pass => {
                let title = "Gate passed";
                tracing::info!(target: NOTICE_TARGET, title, "{self}");
                Ok(())
            }
            VerdictOutcome::Fail => Err(GateError::Failed(self)),
        }
    }
}

impl From<&GateVerdict> for VerdictOutcome {
    /// Maps the verdict to the outcome it implies.
    fn from(verdict: &GateVerdict) -> Self {
        match verdict {
            GateVerdict::Requested(outcome, _) => *outcome,
            GateVerdict::AllSucceeded | GateVerdict::Replaced(_) => Self::Pass,
            GateVerdict::JobsFailed(_)
            | GateVerdict::CancelledWithNoNewerRun(_)
            | GateVerdict::PlanDidNotRun(_) => Self::Fail,
        }
    }
}

impl Display for GateVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Requested(_, message) => message.fmt(f),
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
            Self::PlanDidNotRun(result) => {
                write!(f, "the plan job didn't succeed: it was {result}")
            }
        }
    }
}

#[cfg(test)]
mod verdict_tests;

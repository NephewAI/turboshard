//! How jobs ended.

use std::fmt::{self, Display};

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};

use super::decision::{Cancelled, Decision, Failed};
use super::reason::Reason;
use super::verdict::{Outcome, Verdict};

/// How a job ended, as `needs.<id>.result` says.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
#[serde(rename_all = "lowercase")]
pub enum JobResult {
    /// It ran and passed.
    Success,
    /// It failed, timed out or crashed.
    Failure,
    /// It was cancelled, maybe by a newer run's concurrency group.
    Cancelled,
    /// It didn't run.
    Skipped,
}

/// Every needed job's result, as `toJSON(needs.*.result)` lists them.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
#[serde(transparent)]
pub struct JobResults(pub Vec<JobResult>);

/// How many jobs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub struct JobCount(pub usize);

impl JobResult {
    /// Whether the result keeps a run green.
    const fn keeps_green(self) -> bool {
        matches!(self, Self::Success | Self::Skipped)
    }
}

impl Display for JobResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Success => "success",
            Self::Failure => "failure",
            Self::Cancelled => "cancelled",
            Self::Skipped => "skipped",
        })
    }
}

impl Display for JobCount {
    /// A count says "1 job" or "n jobs".
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::commands::JobCount;
    ///
    /// assert_eq!(JobCount(1).to_string(), "1 job");
    /// assert_eq!(JobCount(2).to_string(), "2 jobs");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            1 => f.write_str("1 job"),
            count => write!(f, "{count} jobs"),
        }
    }
}

impl JobResults {
    /// How many jobs ended with this result.
    fn count(&self, result: JobResult) -> JobCount {
        JobCount(self.0.iter().filter(|found| **found == result).count())
    }

    /// Applies the rules after fail and pass: success, failure, cancellation.
    #[must_use]
    pub fn judge(&self, plan: JobResult) -> Decision {
        let (failed, cancelled) = (
            self.count(JobResult::Failure),
            self.count(JobResult::Cancelled),
        );
        let green = self.0.iter().all(|result| result.keeps_green());
        if plan == JobResult::Success && green {
            Decision::Settled(Verdict::new(Outcome::Pass, Reason::AllSucceeded))
        } else if failed.0 > 0 {
            Decision::Failure(Failed(failed))
        } else if cancelled.0 > 0 {
            Decision::Cancelled(Cancelled(cancelled))
        } else {
            let reason = Reason::PlanDidNotRun { result: plan };
            Decision::Settled(Verdict::new(Outcome::Fail, reason))
        }
    }
}

#[cfg(test)]
mod tests;

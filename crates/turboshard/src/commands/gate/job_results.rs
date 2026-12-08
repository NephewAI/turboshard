//! The result of a single job and the list of results that the gate judges.

use std::fmt::{self, Display};

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};

/// # Job Result
///
/// How one job ended, as GitHub reports it in `needs.<id>.result`.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
#[serde(rename_all = "lowercase")]
pub enum JobResult {
    /// The job ran and passed.
    Success,
    /// The job failed, timed out or crashed.
    Failure,
    /// The job was cancelled, possibly by the concurrency group of a newer run.
    Cancelled,
    /// The job did not run.
    Skipped,
}

/// # Job Result List
///
/// The results of every job the gate needs, in the order
/// `toJSON(needs.*.result)` lists them.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
#[serde(transparent)]
pub struct JobResults(pub Vec<JobResult>);

/// # Job Count
///
/// A number of jobs, which displays as `1 job` or `n jobs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub struct JobCount(pub usize);

impl JobResult {
    /// Whether the result keeps a run green, which holds for success and
    /// skipped.
    pub(super) const fn keeps_green(self) -> bool {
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
    /// Writes the count as `1 job` or `n jobs`.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::JobCount;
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
    /// Counts the jobs that ended with the given result.
    pub(super) fn count_jobs_ended_with(&self, result: JobResult) -> JobCount {
        JobCount(self.0.iter().filter(|found| **found == result).count())
    }
}

#[cfg(test)]
mod job_results_tests;

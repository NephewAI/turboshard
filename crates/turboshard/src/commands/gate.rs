//! The gate: the run's verdict from every job's result, as pure rules.

use std::fmt::{self, Display};
use std::process::ExitCode;

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};

use super::CommandError;
use crate::actions::protocol::Message;
use crate::environment::JsonInput;
use crate::exit::{Classified, Exit, Failure};
use crate::logging::NOTICE_TARGET;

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

/// Inputs of `command: gate`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct GateInputs {
    /// Every needed job's result, as toJSON(needs.*.result)
    #[serde(default)]
    pub results: Option<JsonInput<JobResults>>,
    /// The plan job's result, as needs.plan.result
    #[serde(default)]
    pub plan_result: Option<JobResult>,
    /// Pass with this message, without judging the jobs
    #[serde(default)]
    pub pass: Option<Message>,
    /// Fail with this message; wins over pass
    #[serde(default)]
    pub fail: Option<Message>,
}

/// Whether the run passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Outcome {
    /// The required check goes green.
    Pass,
    /// The required check goes red.
    Fail,
}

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

/// The gate's final word.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Verdict {
    /// Pass or fail.
    pub outcome: Outcome,
    /// Why.
    pub reason: Reason,
}

/// Jobs that failed: the gate fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub struct Failed(pub JobCount);

/// Jobs that were cancelled with nothing failed: pass only if a newer run replaced this one.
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

/// Something the gate can't judge.
#[derive(Debug, thiserror::Error)]
pub enum GateError {
    /// Neither `results` nor `pass` nor `fail` is set.
    #[error(
        "the gate has nothing to judge: set `results: ${{{{ toJSON(needs.*.result) }}}}` and `plan-result: ${{{{ needs.plan.result }}}}`, or `pass` or `fail`"
    )]
    NothingToJudge,
    /// `results` is set without `plan-result`.
    #[error(
        "`results` needs `plan-result: ${{{{ needs.<plan job>.result }}}}` beside it"
    )]
    NoPlanResult,
}

/// The line logged for a gate that passed, a notice.
struct Passed<'a>(&'a Reason);

/// The line logged for a gate that failed, an error.
struct Refused<'a>(&'a Reason);

/// The gate command.
#[derive(Debug, Clone, Copy)]
pub struct Gate;

impl Passed<'_> {
    /// Logs it where it shows by default.
    fn log(&self) {
        let reason = self.0;
        tracing::info!(target: NOTICE_TARGET, title = "Gate passed", "{reason}");
    }
}

impl Refused<'_> {
    /// Logs it as an error.
    fn log(&self) {
        let reason = self.0;
        tracing::error!(title = "Gate failed", "{reason}");
    }
}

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
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            1 => f.write_str("1 job"),
            count => write!(f, "{count} jobs"),
        }
    }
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
    const fn new(outcome: Outcome, reason: Reason) -> Self {
        Self { outcome, reason }
    }

    /// Logs the verdict: a pass as a notice, so it shows by default, a fail as an error.
    fn announce(&self) {
        match self.outcome {
            Outcome::Pass => Passed(&self.reason).log(),
            Outcome::Fail => Refused(&self.reason).log(),
        }
    }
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
    /// The verdict, or the error for the part that isn't built: asking GitHub about a newer run.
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

impl JobResults {
    /// How many jobs ended with this result.
    fn count(&self, result: JobResult) -> JobCount {
        JobCount(self.0.iter().filter(|found| **found == result).count())
    }

    /// Applies the rules after `fail` and `pass`: success, then failure, then cancellation.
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

impl GateInputs {
    /// Decides in order: `fail`, `pass`, all green, a failed job, a cancelled job.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::commands::{Decision, GateInputs, Outcome};
    ///
    /// let inputs: GateInputs = serde_json::from_str(r#"{"fail": "held", "pass": "ok"}"#).unwrap();
    /// let Ok(Decision::Settled(verdict)) = inputs.decide() else { panic!() };
    /// assert_eq!(verdict.outcome, Outcome::Fail);
    /// ```
    pub fn decide(&self) -> Result<Decision, GateError> {
        let requested = |outcome, message: &Message| {
            Ok(Decision::Settled(Verdict::new(
                outcome,
                Reason::Requested(message.clone()),
            )))
        };
        match (&self.fail, &self.pass, &self.results, self.plan_result) {
            (Some(message), ..) => requested(Outcome::Fail, message),
            (None, Some(message), ..) => requested(Outcome::Pass, message),
            (None, None, Some(results), Some(plan)) => {
                Ok(results.0.judge(plan))
            }
            (None, None, Some(_), None) => Err(GateError::NoPlanResult),
            (None, None, None, _) => Err(GateError::NothingToJudge),
        }
    }
}

impl Classified for GateError {
    fn exit(&self) -> Exit {
        Exit::Config
    }
}

impl Gate {
    /// Judges the run and says how the process exits; the newer-run lookup comes with the API.
    pub fn run(inputs: &GateInputs) -> Result<ExitCode, Failure> {
        let verdict = inputs.decide()?.settle()?;
        verdict.announce();
        Ok(verdict.outcome.exit().code())
    }
}

#[cfg(test)]
mod tests;

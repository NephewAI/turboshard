//! The gate: the run's verdict from every job's result, as pure rules.

use std::collections::BTreeMap;
use std::fmt::{self, Display};
use std::process::ExitCode;

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};

use crate::actions::protocol::Message;
use crate::environment::JsonInput;
use crate::exit::{Classified, Exit};

text_type!(
    /// A job's id in the gate job's `needs`.
    JobId
);

text_type!(
    /// The name of one of a job's outputs.
    JobOutputName
);

text_type!(
    /// The value of one of a job's outputs.
    JobOutputValue
);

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

/// One entry of `toJSON(needs)`.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
pub struct Job {
    /// How the job ended.
    pub result: JobResult,
    /// What the job set as outputs.
    #[serde(default)]
    pub outputs: BTreeMap<JobOutputName, JobOutputValue>,
}

/// The gate job's `needs`, by job id.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
#[serde(transparent)]
pub struct Needs(pub BTreeMap<JobId, Job>);

/// Job ids, in id order.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct JobIds(pub Vec<JobId>);

/// Inputs of `command: gate`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct GateInputs {
    /// The gate job's needs, as toJSON(needs)
    #[serde(default)]
    pub needs: Option<JsonInput<Needs>>,
    /// Pass with this message, without judging the jobs
    #[serde(default)]
    pub pass: Option<Message>,
    /// Fail with this message; wins over pass
    #[serde(default)]
    pub fail: Option<Message>,
    /// Id of the job that ran plan, which must have succeeded
    #[serde(default = "JobId::plan")]
    pub plan_job: JobId,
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
    /// These jobs failed.
    JobsFailed(JobIds),
    /// These jobs were cancelled, and a newer run replaced this one.
    Replaced(JobIds),
    /// These jobs were cancelled, and no newer run exists.
    CancelledWithNoNewerRun(JobIds),
    /// Nothing failed or was cancelled, yet the plan job didn't succeed.
    PlanDidNotRun {
        /// The plan job.
        job: JobId,
        /// How it ended.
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

/// Jobs that failed: the gate fails, and the caller fetches their failed lists for the summary.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Failed(pub JobIds);

/// Jobs that were cancelled with nothing failed: pass only if a newer run replaced this one.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Cancelled(pub JobIds);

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
    /// Neither `needs` nor `pass` nor `fail` is set.
    #[error(
        "the gate has nothing to judge: set `needs: ${{{{ toJSON(needs) }}}}`, or `pass` or `fail`"
    )]
    NothingToJudge,
    /// The plan job isn't among the gate's needs.
    #[error(
        "the plan job `{plan_job}` isn't one of the gate's needs ({jobs}): add it to `needs` or set `plan-job`"
    )]
    UnknownPlanJob {
        /// The `plan-job` input.
        plan_job: JobId,
        /// The jobs in `needs`.
        jobs: JobIds,
    },
}

/// The gate command.
#[derive(Debug, Clone, Copy)]
pub struct Gate;

impl JobId {
    /// The default `plan-job`.
    #[must_use]
    pub fn plan() -> Self {
        Self::from("plan")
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

impl Display for JobIds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ids: Vec<&str> = self.0.iter().map(AsRef::as_ref).collect();
        f.write_str(&ids.join(", "))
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
            Self::PlanDidNotRun { job, result } => {
                write!(
                    f,
                    "the plan job `{job}` didn't succeed: it was {result}"
                )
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
}

impl Failed {
    /// The verdict: fail, naming the jobs.
    #[must_use]
    pub fn verdict(self) -> Verdict {
        Verdict::new(Outcome::Fail, Reason::JobsFailed(self.0))
    }
}

impl Cancelled {
    /// The verdict once GitHub has said whether a newer run replaced this one.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::commands::{Cancelled, JobId, JobIds, NewerRun, Outcome};
    ///
    /// let cancelled = Cancelled(JobIds(vec![JobId::from("shard")]));
    /// assert_eq!(cancelled.clone().judge(NewerRun::Exists).outcome, Outcome::Pass);
    /// assert_eq!(cancelled.judge(NewerRun::Absent).outcome, Outcome::Fail);
    /// ```
    #[must_use]
    pub fn judge(self, newer: NewerRun) -> Verdict {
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

impl Needs {
    /// The jobs that ended with this result, in id order.
    fn with(&self, result: JobResult) -> JobIds {
        let jobs = self.0.iter().filter(|(_, job)| job.result == result);
        JobIds(jobs.map(|(id, _)| id.clone()).collect())
    }

    /// Applies the rules after `fail` and `pass`: success, then failure, then cancellation.
    pub fn judge(&self, plan_job: &JobId) -> Result<Decision, GateError> {
        let plan =
            self.0
                .get(plan_job)
                .ok_or_else(|| GateError::UnknownPlanJob {
                    plan_job: plan_job.clone(),
                    jobs: JobIds(self.0.keys().cloned().collect()),
                })?;
        let (failed, cancelled) = (
            self.with(JobResult::Failure),
            self.with(JobResult::Cancelled),
        );
        let green = self.0.values().all(|job| job.result.keeps_green());
        Ok(if plan.result == JobResult::Success && green {
            Decision::Settled(Verdict::new(Outcome::Pass, Reason::AllSucceeded))
        } else if !failed.0.is_empty() {
            Decision::Failure(Failed(failed))
        } else if !cancelled.0.is_empty() {
            Decision::Cancelled(Cancelled(cancelled))
        } else {
            let reason = Reason::PlanDidNotRun {
                job: plan_job.clone(),
                result: plan.result,
            };
            Decision::Settled(Verdict::new(Outcome::Fail, reason))
        })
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
        match (&self.fail, &self.pass, &self.needs) {
            (Some(message), _, _) => requested(Outcome::Fail, message),
            (None, Some(message), _) => requested(Outcome::Pass, message),
            (None, None, Some(needs)) => needs.0.judge(&self.plan_job),
            (None, None, None) => Err(GateError::NothingToJudge),
        }
    }
}

impl Classified for GateError {
    fn exit(&self) -> Exit {
        Exit::Config
    }
}

impl Gate {
    /// Judges the run and says how the process exits; the failure summary and newer-run lookup come with the API.
    pub fn run(inputs: &GateInputs) -> eyre::Result<ExitCode> {
        let verdict = match inputs.decide()? {
            Decision::Settled(verdict) => verdict,
            Decision::Failure(failed) => failed.verdict(),
            Decision::Cancelled(_) => {
                let what = Message::from(
                    "asking GitHub whether a newer run replaced this one",
                );
                return Err(super::CommandError::NotBuilt { what }.into());
            }
        };
        match verdict.outcome {
            Outcome::Pass => tracing::info!("gate passed: {}", verdict.reason),
            Outcome::Fail => {
                tracing::error!(title = "Gate failed", "{}", verdict.reason);
            }
        }
        Ok(verdict.outcome.exit().code())
    }
}

#[cfg(test)]
mod tests;

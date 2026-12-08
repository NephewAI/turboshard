//! The input struct of the `gate` command and the rules that pick its verdict
//! from them.

use serde::Deserialize;

use super::error::GateError;
use super::job_results::{JobResult, JobResults};
use super::verdict::{GateVerdict, NewerRun, VerdictOutcome};
use crate::environment::{JsonInput, ProcessEnvironment};

/// # Gate Command Inputs
///
/// The inputs of `command: gate`, which judges the whole run once the other
/// jobs have finished.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct GateInputs {
    /// The result of every job the gate needs, passed as
    /// `toJSON(needs.*.result)`; `None` when unset.
    #[serde(default)]
    pub results: Option<JsonInput<JobResults>>,
    /// The plan job's result, passed as `needs.plan.result`; `None` when unset.
    #[serde(default)]
    pub plan_result: Option<JobResult>,
    /// A message that makes the gate pass without judging the jobs.
    #[serde(default)]
    pub pass: Option<String>,
    /// A message that makes the gate fail; it wins over `pass`.
    #[serde(default)]
    pub fail: Option<String>,
}

impl GateInputs {
    /// # Judge Run
    ///
    /// Decides the run's verdict, asking the cache or GitHub when the verdict
    /// needs it. It explains any failed job in the log and returns an error
    /// unless the verdict passes.
    pub async fn judge_run(
        &self,
        environment: &ProcessEnvironment,
    ) -> eyre::Result<()> {
        let verdict =
            self.decide_verdict(|| environment.find_newer_run()).await?;
        if matches!(verdict, GateVerdict::JobsFailed(_)) {
            let explained = environment.explain_failed_run().await;
            explained
                .inspect_err(|error| {
                    tracing::warn!(%error, "couldn't tell why the run failed");
                })
                .ok();
        }
        Ok(verdict.conclude_gate()?)
    }

    /// # Decide Gate Verdict
    ///
    /// Picks the verdict from the inputs in order: `fail`, `pass`, then the job
    /// results. A cancelled job calls `newer` to learn whether a newer run
    /// replaced this one.
    pub async fn decide_verdict(
        &self,
        newer: impl AsyncFnOnce() -> eyre::Result<NewerRun>,
    ) -> eyre::Result<GateVerdict> {
        match self.choose_ruling()? {
            GateRuling::Requested(verdict) => Ok(verdict),
            GateRuling::JudgeJobs(results, plan) => {
                GateVerdict::judge_jobs(results, plan, newer).await
            }
        }
    }

    /// Chooses how the inputs rule, in order: `fail`, `pass`, then the job
    /// results, and refuses inputs that cannot be judged.
    pub(super) fn choose_ruling(&self) -> Result<GateRuling<'_>, GateError> {
        let requested = |outcome, message: &String| {
            Ok(GateRuling::Requested(GateVerdict::Requested(
                outcome,
                message.clone(),
            )))
        };
        match (&self.fail, &self.pass, &self.results, self.plan_result) {
            (Some(message), ..) => requested(VerdictOutcome::Fail, message),
            (None, Some(message), ..) => {
                requested(VerdictOutcome::Pass, message)
            }
            (None, None, Some(results), Some(plan)) => {
                Ok(GateRuling::JudgeJobs(&results.0, plan))
            }
            (None, None, Some(_), None) => Err(GateError::NoPlanResult),
            (None, None, None, _) => Err(GateError::NothingToJudge),
        }
    }
}

/// # Gate Ruling
///
/// What the inputs of the gate settle: a verdict that `pass` or `fail`
/// requested, or the job results that still need judging.
pub(super) enum GateRuling<'a> {
    /// The `pass` or `fail` input fixed the verdict.
    Requested(GateVerdict),
    /// The verdict follows from these job results and the plan job's result.
    JudgeJobs(&'a JobResults, JobResult),
}

#[cfg(test)]
mod inputs_tests;

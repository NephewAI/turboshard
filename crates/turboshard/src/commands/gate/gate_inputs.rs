//! Inputs of `command: gate`.

use serde::Deserialize;

use super::gate_error::GateError;
use super::gate_io::GateIo;
use super::job_results::{JobResult, JobResults};
use super::gate_verdict::{GateVerdict, NewerRun, VerdictOutcome};
use crate::commands::run::RunError;
use crate::environment::{JsonInput, ProcessEnvironment};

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
    pub pass: Option<String>,
    /// Fail with this message; wins over pass
    #[serde(default)]
    pub fail: Option<String>,
}

impl GateInputs {
    /// Judges the run, asking the cache or GitHub when the verdict needs it.
    pub async fn judge_run(
        &self,
        environment: &ProcessEnvironment,
    ) -> eyre::Result<()> {
        let io = GateIo::new(environment);
        let verdict = self.decide_verdict(|| io.find_newer_run()).await?;
        if matches!(verdict, GateVerdict::JobsFailed(_)) {
            let explained = io.explain_failed_run().await;
            explained
                .inspect_err(|error| {
                    tracing::warn!(%error, "couldn't tell why the run failed");
                })
                .ok();
        }
        Ok(verdict.conclude_gate()?)
    }

    /// Fail, pass, all green, a failed job, then a cancelled job asks `newer`.
    pub async fn decide_verdict(
        &self,
        newer: impl AsyncFnOnce() -> Result<NewerRun, RunError>,
    ) -> Result<GateVerdict, GateError> {
        let requested = |outcome, message: &String| {
            Ok(GateVerdict::Requested(outcome, message.clone()))
        };
        match (&self.fail, &self.pass, &self.results, self.plan_result) {
            (Some(message), ..) => requested(VerdictOutcome::Fail, message),
            (None, Some(message), ..) => {
                requested(VerdictOutcome::Pass, message)
            }
            (None, None, Some(results), Some(plan)) => {
                Ok(GateVerdict::judge_jobs(&results.0, plan, newer).await?)
            }
            (None, None, Some(_), None) => Err(GateError::NoPlanResult),
            (None, None, None, _) => Err(GateError::NothingToJudge),
        }
    }
}

#[cfg(test)]
mod tests;

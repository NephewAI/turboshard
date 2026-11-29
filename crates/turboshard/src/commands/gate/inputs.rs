//! Inputs of `command: gate`.

use serde::Deserialize;

use super::error::GateError;
use super::results::{JobResult, JobResults};
use super::verdict::{NewerRun, Outcome, Verdict};
use crate::commands::run::RunError;
use crate::environment::JsonInput;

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
    /// Fail, pass, all green, a failed job, then a cancelled job asks `newer`.
    pub async fn decide(
        &self,
        newer: impl AsyncFnOnce() -> Result<NewerRun, RunError>,
    ) -> Result<Verdict, GateError> {
        let requested = |outcome, message: &String| {
            Ok(Verdict::Requested(outcome, message.clone()))
        };
        match (&self.fail, &self.pass, &self.results, self.plan_result) {
            (Some(message), ..) => requested(Outcome::Fail, message),
            (None, Some(message), ..) => requested(Outcome::Pass, message),
            (None, None, Some(results), Some(plan)) => {
                Ok(Verdict::judge_jobs(&results.0, plan, newer).await?)
            }
            (None, None, Some(_), None) => Err(GateError::NoPlanResult),
            (None, None, None, _) => Err(GateError::NothingToJudge),
        }
    }
}

#[cfg(test)]
mod tests;

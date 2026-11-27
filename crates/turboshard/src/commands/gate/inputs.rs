//! Inputs of `command: gate`.

use serde::Deserialize;

use super::decision::Decision;
use super::error::GateError;
use super::reason::Reason;
use super::results::{JobResult, JobResults};
use super::verdict::{Outcome, Verdict};
use crate::actions::protocol::Message;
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
    pub pass: Option<Message>,
    /// Fail with this message; wins over pass
    #[serde(default)]
    pub fail: Option<Message>,
}

impl GateInputs {
    /// Decides in order: fail, pass, all green, a failed job, a cancelled job.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::commands::{Decision, GateInputs, Outcome};
    ///
    /// let json = r#"{"fail": "held", "pass": "ok"}"#;
    /// let inputs: GateInputs = serde_json::from_str(json).unwrap();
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

#[cfg(test)]
mod tests;

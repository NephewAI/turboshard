//! The run variables that the runner sets on every step, read as plain values.

use turboshard_plan::{PlanStep, RunAttempt, RunId};

use super::EnvironmentError;
use super::captured::CapturedVars;
use super::known::KnownVar;

/// # Guaranteed Run Variables
///
/// The `GITHUB_*` variables that the runner sets on every step and that
/// turboshard needs after startup. Reading the environment fails when one is
/// unset, so these fields never stand in for a missing variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuaranteedRun {
    /// The `GITHUB_REPOSITORY` variable, as `owner/name`.
    pub repository: String,
    /// The `GITHUB_API_URL` variable, the URL of the GitHub API.
    pub api_url: String,
    /// The `GITHUB_RUN_ID` variable.
    pub run_id: RunId,
    /// The `GITHUB_RUN_ATTEMPT` variable.
    pub run_attempt: RunAttempt,
    /// The `GITHUB_WORKFLOW_REF` variable.
    pub workflow_ref: String,
    /// The step that is running, from `GITHUB_JOB` and `GITHUB_ACTION`.
    pub step: PlanStep,
    /// The `GITHUB_EVENT_NAME` variable.
    pub event_name: String,
    /// The `GITHUB_REF_NAME` variable, the short name of the ref.
    pub ref_name: String,
}

impl CapturedVars {
    /// Returns the text of every variable in `vars`, in order, or `None` when
    /// any of them is unset.
    fn read_all_text<const COUNT: usize>(
        &self,
        vars: [KnownVar; COUNT],
    ) -> Option<[String; COUNT]> {
        let texts: Option<Vec<String>> =
            vars.into_iter().map(|var| self.read_text(var)).collect();
        texts?.try_into().ok()
    }

    /// Returns the step that is running, from `GITHUB_JOB` and
    /// `GITHUB_ACTION`, or `None` when either is unset.
    fn read_plan_step(&self) -> Option<PlanStep> {
        self.read_text(KnownVar::JOB)
            .zip(self.read_text(KnownVar::ACTION))
            .map(|(job, action)| PlanStep { job, action })
    }

    /// Reads the guaranteed run variables, or fails naming every variable the
    /// runner should have set and did not.
    pub(super) fn guaranteed_run(
        &self,
    ) -> Result<GuaranteedRun, EnvironmentError> {
        let run_id = self.read_parsed(KnownVar::RUN_ID)?.map(RunId);
        let attempt = self.read_parsed(KnownVar::RUN_ATTEMPT)?.map(RunAttempt);
        let texts = self.read_all_text([
            KnownVar::REPOSITORY,
            KnownVar::API_URL,
            KnownVar::WORKFLOW_REF,
            KnownVar::EVENT_NAME,
            KnownVar::REF_NAME,
        ]);
        run_id
            .zip(attempt)
            .zip(texts)
            .zip(self.read_plan_step())
            .map(|(((run_id, run_attempt), texts), step)| {
                let [repository, api_url, workflow_ref, event_name, ref_name] =
                    texts;
                GuaranteedRun {
                    repository,
                    api_url,
                    run_id,
                    run_attempt,
                    workflow_ref,
                    step,
                    event_name,
                    ref_name,
                }
            })
            .ok_or_else(|| EnvironmentError::Missing {
                names: KnownVar::list_unset(self),
            })
    }
}

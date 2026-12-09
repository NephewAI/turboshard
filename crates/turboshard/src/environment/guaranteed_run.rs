//! The run variables that the runner sets on every step, read as plain values.

use turboshard_plan::{RunAttempt, RunId};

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
    /// The `GITHUB_EVENT_NAME` variable.
    pub event_name: String,
    /// The `GITHUB_REF_NAME` variable, the short name of the ref.
    pub ref_name: String,
}

impl CapturedVars {
    /// Reads the guaranteed run variables, or fails naming every variable the
    /// runner should have set and did not.
    pub(super) fn guaranteed_run(
        &self,
    ) -> Result<GuaranteedRun, EnvironmentError> {
        let run_id = self.read_parsed(KnownVar::RUN_ID)?.map(RunId);
        let attempt = self.read_parsed(KnownVar::RUN_ATTEMPT)?.map(RunAttempt);
        run_id
            .zip(attempt)
            .zip(self.read_text(KnownVar::REPOSITORY))
            .zip(self.read_text(KnownVar::API_URL))
            .zip(self.read_text(KnownVar::WORKFLOW_REF))
            .zip(self.read_text(KnownVar::EVENT_NAME))
            .zip(self.read_text(KnownVar::REF_NAME))
            .map(
                |(
                    (((((run_id, run_attempt), repository), api_url), wf), ev),
                    rn,
                )| {
                    GuaranteedRun {
                        repository,
                        api_url,
                        run_id,
                        run_attempt,
                        workflow_ref: wf,
                        event_name: ev,
                        ref_name: rn,
                    }
                },
            )
            .ok_or_else(|| EnvironmentError::Missing {
                names: KnownVar::list_unset(self),
            })
    }
}

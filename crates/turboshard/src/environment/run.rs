//! The workflow run, from the `GITHUB_*` variables.

use turboshard_plan::{RunAttempt, RunId};
use turboshard_setups::{RunContext, RunNumber};

use super::EnvironmentError;
use super::captured_vars::CapturedVars;
use super::known_var::KnownVar;

impl CapturedVars {
    /// The run the `GITHUB_*` variables describe.
    pub(super) fn run_context(&self) -> Result<RunContext, EnvironmentError> {
        Ok(RunContext {
            repository: self.read_text(KnownVar::REPOSITORY),
            repository_owner: self.read_text(KnownVar::REPOSITORY_OWNER),
            actor: self.read_text(KnownVar::ACTOR),
            triggering_actor: self.read_text(KnownVar::TRIGGERING_ACTOR),
            job: self.read_text(KnownVar::JOB),
            workflow: self.read_text(KnownVar::WORKFLOW),
            run_number: self.read_parsed(KnownVar::RUN_NUMBER)?.map(RunNumber),
            base_ref: self.read_text(KnownVar::BASE_REF),
            api_url: self.read_text(KnownVar::API_URL),
            server_url: self.read_text(KnownVar::SERVER_URL),
            run_id: self.read_parsed(KnownVar::RUN_ID)?.map(RunId),
            run_attempt: self
                .read_parsed(KnownVar::RUN_ATTEMPT)?
                .map(RunAttempt),
            workflow_ref: self.read_text(KnownVar::WORKFLOW_REF),
            event_name: self.read_text(KnownVar::EVENT_NAME),
            event_path: self.read_path(KnownVar::EVENT_PATH),
            sha: self.read_text(KnownVar::SHA),
            git_ref: self.read_text(KnownVar::REF),
            ref_name: self.read_text(KnownVar::REF_NAME),
            head_ref: self.read_text(KnownVar::HEAD_REF),
            workspace: self.read_path(KnownVar::WORKSPACE),
        })
    }
}

#[cfg(test)]
mod tests;

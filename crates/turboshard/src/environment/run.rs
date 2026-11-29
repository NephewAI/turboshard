//! The workflow run, from the `GITHUB_*` variables.

use turboshard_plan::{RunAttempt, RunId};
use turboshard_setups::{RunContext, RunNumber};

use super::var::Var;
use super::vars::Vars;
use super::{EnvironmentError, Host};

impl Vars {
    /// The run the `GITHUB_*` variables describe.
    pub(super) fn run_context(&self) -> Result<RunContext, EnvironmentError> {
        Ok(RunContext {
            repository: self.text(Var::REPOSITORY),
            repository_owner: self.text(Var::REPOSITORY_OWNER),
            actor: self.text(Var::ACTOR),
            triggering_actor: self.text(Var::TRIGGERING_ACTOR),
            job: self.text(Var::JOB),
            workflow: self.text(Var::WORKFLOW),
            run_number: self.parsed(Var::RUN_NUMBER)?.map(RunNumber),
            base_ref: self.text(Var::BASE_REF),
            api_url: self.text(Var::API_URL),
            server_url: self.text(Var::SERVER_URL),
            run_id: self.parsed(Var::RUN_ID)?.map(RunId),
            run_attempt: self.parsed(Var::RUN_ATTEMPT)?.map(RunAttempt),
            workflow_ref: self.text(Var::WORKFLOW_REF),
            event_name: self.text(Var::EVENT_NAME),
            event_path: self.path(Var::EVENT_PATH),
            sha: self.text(Var::SHA),
            git_ref: self.text(Var::REF),
            ref_name: self.text(Var::REF_NAME),
            head_ref: self.text(Var::HEAD_REF),
            workspace: self.path(Var::WORKSPACE),
        })
    }

    /// Whether this is a GitHub runner.
    pub(super) fn host(&self) -> Host {
        Host::read(self)
    }
}

#[cfg(test)]
mod tests;

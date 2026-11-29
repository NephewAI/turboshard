//! The workflow run, from the `GITHUB_*` variables.

use std::path::PathBuf;

use super::var::Var;
use super::vars::Vars;
use super::{EnvironmentError, Host, RunAttempt, RunId, RunNumber};

/// The workflow run, from the `GITHUB_*` variables.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunContext {
    /// Whether this is a GitHub runner.
    pub host: Host,
    /// `GITHUB_REPOSITORY`.
    pub repository: Option<String>,
    /// `GITHUB_REPOSITORY_OWNER`.
    pub repository_owner: Option<String>,
    /// `GITHUB_ACTOR`.
    pub actor: Option<String>,
    /// `GITHUB_TRIGGERING_ACTOR`.
    pub triggering_actor: Option<String>,
    /// `GITHUB_JOB`.
    pub job: Option<String>,
    /// `GITHUB_WORKFLOW`.
    pub workflow: Option<String>,
    /// `GITHUB_RUN_NUMBER`.
    pub run_number: Option<RunNumber>,
    /// `GITHUB_BASE_REF`, set on pull requests only.
    pub base_ref: Option<String>,
    /// `GITHUB_API_URL`.
    pub api_url: Option<String>,
    /// `GITHUB_SERVER_URL`.
    pub server_url: Option<String>,
    /// `GITHUB_RUN_ID`.
    pub run_id: Option<RunId>,
    /// `GITHUB_RUN_ATTEMPT`.
    pub run_attempt: Option<RunAttempt>,
    /// `GITHUB_WORKFLOW_REF`.
    pub workflow_ref: Option<String>,
    /// `GITHUB_EVENT_NAME`.
    pub event_name: Option<String>,
    /// `GITHUB_EVENT_PATH`, the file holding the event's payload.
    pub event_path: Option<PathBuf>,
    /// `GITHUB_SHA`.
    pub sha: Option<String>,
    /// `GITHUB_REF`.
    pub git_ref: Option<String>,
    /// `GITHUB_REF_NAME`.
    pub ref_name: Option<String>,
    /// `GITHUB_HEAD_REF`, set on pull requests only.
    pub head_ref: Option<String>,
    /// `GITHUB_WORKSPACE`, where the repository is checked out.
    pub workspace: Option<PathBuf>,
}

impl RunContext {
    /// The run from the `GITHUB_*` variables.
    pub(super) fn from_vars(vars: &Vars) -> Result<Self, EnvironmentError> {
        Ok(Self {
            host: Host::read(vars),
            repository: vars.text(Var::REPOSITORY),
            repository_owner: vars.text(Var::REPOSITORY_OWNER),
            actor: vars.text(Var::ACTOR),
            triggering_actor: vars.text(Var::TRIGGERING_ACTOR),
            job: vars.text(Var::JOB),
            workflow: vars.text(Var::WORKFLOW),
            run_number: vars.parsed(Var::RUN_NUMBER)?,
            base_ref: vars.text(Var::BASE_REF),
            api_url: vars.text(Var::API_URL),
            server_url: vars.text(Var::SERVER_URL),
            run_id: vars.parsed(Var::RUN_ID)?,
            run_attempt: vars.parsed(Var::RUN_ATTEMPT)?,
            workflow_ref: vars.text(Var::WORKFLOW_REF),
            event_name: vars.text(Var::EVENT_NAME),
            event_path: vars.path(Var::EVENT_PATH),
            sha: vars.text(Var::SHA),
            git_ref: vars.text(Var::REF),
            ref_name: vars.text(Var::REF_NAME),
            head_ref: vars.text(Var::HEAD_REF),
            workspace: vars.path(Var::WORKSPACE),
        })
    }

    /// Whether this is a GitHub runner.
    #[must_use]
    pub fn on_github(&self) -> bool {
        self.host == Host::Github
    }
}

#[cfg(test)]
mod tests;

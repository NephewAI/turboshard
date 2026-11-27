//! The workflow run, from the `GITHUB_*` variables.

use std::path::PathBuf;

use super::var::Var;
use super::vars::Vars;
use super::{
    ApiUrl, EnvironmentError, EventName, GitRef, HeadRef, Host, RefName,
    Repository, RunAttempt, RunId, ServerUrl, Sha, WorkflowRef,
};

/// The workflow run, from the `GITHUB_*` variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunContext {
    /// Whether this is a GitHub runner.
    pub host: Host,
    /// `GITHUB_REPOSITORY`.
    pub repository: Option<Repository>,
    /// `GITHUB_API_URL`.
    pub api_url: Option<ApiUrl>,
    /// `GITHUB_SERVER_URL`.
    pub server_url: Option<ServerUrl>,
    /// `GITHUB_RUN_ID`.
    pub run_id: Option<RunId>,
    /// `GITHUB_RUN_ATTEMPT`.
    pub run_attempt: Option<RunAttempt>,
    /// `GITHUB_WORKFLOW_REF`.
    pub workflow_ref: Option<WorkflowRef>,
    /// `GITHUB_EVENT_NAME`.
    pub event_name: Option<EventName>,
    /// `GITHUB_EVENT_PATH`, the file holding the event's payload.
    pub event_path: Option<PathBuf>,
    /// `GITHUB_SHA`.
    pub sha: Option<Sha>,
    /// `GITHUB_REF`.
    pub git_ref: Option<GitRef>,
    /// `GITHUB_REF_NAME`.
    pub ref_name: Option<RefName>,
    /// `GITHUB_HEAD_REF`, set on pull requests only.
    pub head_ref: Option<HeadRef>,
    /// `GITHUB_WORKSPACE`, where the repository is checked out.
    pub workspace: Option<PathBuf>,
}

impl RunContext {
    /// The run from the `GITHUB_*` variables.
    pub(super) fn from_vars(vars: &Vars) -> Result<Self, EnvironmentError> {
        Ok(Self {
            host: Host::read(vars),
            repository: vars.text(Var::REPOSITORY),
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

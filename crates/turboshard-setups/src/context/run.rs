//! The workflow run, as the `github` context reads it.

use std::path::PathBuf;

use bolero_generator::TypeGenerator;
use turboshard_plan::{RunAttempt, RunId};

/// The run's number in its workflow, from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub struct RunNumber(pub u64);

/// The workflow run, from the `GITHUB_*` variables.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunContext {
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

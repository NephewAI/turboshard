//! This module holds the workflow run as the `github` context reads it.

use std::path::PathBuf;

use bolero_generator::TypeGenerator;
use serde_json::Value;
use turboshard_plan::{Event, RunAttempt, RunId, Sha};

use crate::SetupError;
use crate::decoding::decode_file_text;

/// # Run Number
///
/// The number of the run in its workflow, counting from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub struct RunNumber(pub u64);

/// # Workflow Run Context
///
/// The workflow run, as read from the `GITHUB_*` variables. A field is `None`
/// when its variable is not set.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunContext {
    /// The `GITHUB_REPOSITORY` variable, as `owner/name`.
    pub repository: Option<String>,
    /// The `GITHUB_REPOSITORY_OWNER` variable.
    pub repository_owner: Option<String>,
    /// The `GITHUB_ACTOR` variable, the user that started the run.
    pub actor: Option<String>,
    /// The `GITHUB_TRIGGERING_ACTOR` variable, the user that started this
    /// attempt.
    pub triggering_actor: Option<String>,
    /// The `GITHUB_JOB` variable, the ID of the current job.
    pub job: Option<String>,
    /// The `GITHUB_WORKFLOW` variable, the workflow's name.
    pub workflow: Option<String>,
    /// The `GITHUB_RUN_NUMBER` variable.
    pub run_number: Option<RunNumber>,
    /// The `GITHUB_BASE_REF` variable, set on pull requests only.
    pub base_ref: Option<String>,
    /// The `GITHUB_API_URL` variable, the URL of the GitHub API.
    pub api_url: Option<String>,
    /// The `GITHUB_SERVER_URL` variable, the URL of the GitHub server.
    pub server_url: Option<String>,
    /// The `GITHUB_RUN_ID` variable.
    pub run_id: Option<RunId>,
    /// The `GITHUB_RUN_ATTEMPT` variable.
    pub run_attempt: Option<RunAttempt>,
    /// The `GITHUB_WORKFLOW_REF` variable.
    pub workflow_ref: Option<String>,
    /// The `GITHUB_EVENT_NAME` variable.
    pub event_name: Option<String>,
    /// The `GITHUB_EVENT_PATH` variable, the file that holds the event's
    /// payload.
    pub event_path: Option<PathBuf>,
    /// The `GITHUB_SHA` variable, the commit that triggered the run.
    pub sha: Option<String>,
    /// The `GITHUB_REF` variable, the full ref that triggered the run.
    pub git_ref: Option<String>,
    /// The `GITHUB_REF_NAME` variable, the short name of the ref.
    pub ref_name: Option<String>,
    /// The `GITHUB_HEAD_REF` variable, set on pull requests only.
    pub head_ref: Option<String>,
    /// The `GITHUB_WORKSPACE` variable, the directory where the repository is
    /// checked out.
    pub workspace: PathBuf,
}

impl From<&RunContext> for turboshard_plan::RunContext {
    /// Converts the run into the one the planner knows. A missing run ID
    /// becomes 0, a missing attempt 1 and a missing commit or event empty text.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::{Event, RunAttempt, RunId, Sha};
    /// use turboshard_setups::RunContext;
    ///
    /// let run = RunContext {
    ///     run_id: Some(RunId(7)),
    ///     run_attempt: Some(RunAttempt(2)),
    ///     sha: Some("abc".to_owned()),
    ///     event_name: Some("push".to_owned()),
    ///     ..RunContext::default()
    /// };
    /// let planned = turboshard_plan::RunContext::from(&run);
    /// assert_eq!(planned.run_id, RunId(7));
    /// assert_eq!(planned.run_attempt, RunAttempt(2));
    /// assert_eq!(planned.sha, Sha::from("abc".to_owned()));
    /// assert_eq!(planned.event, Event::from("push".to_owned()));
    /// ```
    fn from(run: &RunContext) -> Self {
        let default = Self::default();
        Self {
            run_id: run.run_id.unwrap_or(default.run_id),
            run_attempt: run.run_attempt.unwrap_or(default.run_attempt),
            sha: run.sha.clone().map_or(default.sha, Sha::from),
            event: run.event_name.clone().map_or(default.event, Event::from),
        }
    }
}

impl RunContext {
    /// Reads the event payload from the event file, or returns `null` when the
    /// run has none.
    pub(super) fn read_event(&self) -> Result<Value, SetupError> {
        let Some(path) = self.event_path.as_ref().filter(|path| path.is_file())
        else {
            return Ok(Value::Null);
        };
        let wrong = |reason: String| SetupError::BadEventFile { reason };
        let bytes = std::fs::read(path).map_err(|e| wrong(e.to_string()))?;
        let json = serde_json::from_str(&decode_file_text(&bytes))
            .map_err(|e| wrong(e.to_string()))?;
        Ok(json)
    }
}

#[cfg(test)]
mod run_context_tests;

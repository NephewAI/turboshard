//! The workflow run, as the `github` context reads it.

use std::path::PathBuf;

use bolero_generator::TypeGenerator;
use serde_json::Value;
use turboshard_plan::{Event, RunAttempt, RunId, Sha};

use crate::SetupError;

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

impl From<&RunContext> for turboshard_plan::RunContext {
    /// The run the planner knows; a local run gets zeros and empty text.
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
    /// The event payload, `null` when the run has none.
    pub(super) fn read_event(&self) -> Result<Value, SetupError> {
        let Some(path) = self.event_path.as_ref().filter(|path| path.is_file())
        else {
            return Ok(Value::Null);
        };
        let wrong = |reason: String| SetupError::BadEventFile { reason };
        let text =
            std::fs::read_to_string(path).map_err(|e| wrong(e.to_string()))?;
        let json =
            serde_json::from_str(&text).map_err(|e| wrong(e.to_string()))?;
        Ok(json)
    }
}

#[cfg(test)]
mod tests;

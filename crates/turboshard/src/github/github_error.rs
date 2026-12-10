//! The error type for a failed call to GitHub.

use std::time::Duration;

use http::StatusCode;
use thiserror::Error;

/// # GitHub Call Error
///
/// The ways that a call to GitHub can fail after its retries are used up.
#[derive(Debug, Error)]
pub enum GitHubError {
    /// The client could not be built, or the call failed or GitHub refused it.
    #[error("the GitHub call failed; check the token and its permissions")]
    Call(#[from] octocrab::Error),
    /// The organization has no runner group with this name.
    #[error("no runner group named {0}")]
    NoSuchRunnerGroup(String),
    /// More runs of the workflow are unfinished than their queued jobs are
    /// read for.
    #[error("over 30 other runs of the workflow are unfinished")]
    TooManyOpenRuns,
    /// The call took longer than its deadline.
    #[error("GitHub took longer than {0:?}")]
    TimedOut(Duration),
}

impl GitHubError {
    /// # Refusal Status Code
    ///
    /// Returns the HTTP status that GitHub refused the call with, or `None`
    /// when the failure was not a refusal.
    #[must_use]
    pub fn status_code(&self) -> Option<StatusCode> {
        match self {
            Self::Call(octocrab::Error::GitHub { source, .. }) => {
                Some(source.status_code)
            }
            _ => None,
        }
    }
}

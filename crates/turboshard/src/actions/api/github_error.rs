//! Why a call to GitHub failed.

use std::time::Duration;

use http::StatusCode;
use thiserror::Error;

/// What can go wrong calling GitHub, after its retries.
#[derive(Debug, Error)]
pub enum GitHubError {
    /// The client could not be built, or the call failed or was refused.
    #[error("the GitHub call failed")]
    TestClient(#[from] octocrab::Error),
    /// The organization has no runner group by this name.
    #[error("no runner group named {0}")]
    NoSuchRunnerGroup(String),
    /// The call outran its deadline.
    #[error("GitHub took longer than {0:?}")]
    TimedOut(Duration),
}

impl GitHubError {
    /// The status GitHub refused with, when it refused.
    #[must_use]
    pub fn status_code(&self) -> Option<StatusCode> {
        match self {
            Self::TestClient(octocrab::Error::GitHub { source, .. }) => {
                Some(source.status_code)
            }
            _ => None,
        }
    }
}

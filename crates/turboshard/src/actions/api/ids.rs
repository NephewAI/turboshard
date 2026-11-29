//! The names and numbers GitHub's API speaks in, each its own type.

use std::fmt;
use std::future::Future;
use std::time::Duration;

use tokio::time::timeout;

use super::GitHubError;

mod address;

pub use address::{ApiUrl, ApiUrlError};

/// A workflow file's path in its repository, like `.github/workflows/ci.yml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkflowPath(pub String);

/// A token GitHub accepts as a bearer; it never prints.
#[derive(Clone, PartialEq, Eq)]
pub struct ApiToken(pub String);

impl fmt::Debug for ApiToken {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("ApiToken(..)")
    }
}

/// The number GitHub gives a workflow run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RunId(pub u64);

/// Which attempt of a workflow run, from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RunAttempt(pub u32);

/// How many of the newest matching runs a listing needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewestRuns(pub u8);

/// How long a call may take before the caller gives up on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CallDeadline(pub Duration);

impl CallDeadline {
    /// Runs `call`, or fails with `TimedOut` once the deadline passes.
    pub(super) async fn run_with_deadline<T>(
        self,
        call: impl Future<Output = Result<T, GitHubError>>,
    ) -> Result<T, GitHubError> {
        timeout(self.0, call)
            .await
            .map_err(|_| GitHubError::TimedOut(self))?
    }
}

#[cfg(test)]
mod tests;

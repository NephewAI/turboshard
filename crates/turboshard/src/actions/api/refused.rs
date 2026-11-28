//! A failed try, and whether trying again could help.

use std::time::Duration;

use http::HeaderMap;

use super::client::Reachability;
use super::{GitHubError, RetryAfter};

/// A failed try, and whether trying again could help.
pub(super) struct Refused {
    /// What to report if no try works.
    pub(super) error: GitHubError,
    /// True for a 5xx, 408, a rate limit that may clear, or a lost request.
    pub(super) transient: bool,
}

impl Refused {
    /// A failed call; a lost connection is transient unless the host refused it.
    pub(super) fn of(error: octocrab::Error, reach: &Reachability) -> Self {
        // Only `Service` is the transport; the other errors are ours.
        let transient = matches!(error, octocrab::Error::Service { .. })
            && !reach.refused();
        Self {
            transient,
            error: error.into(),
        }
    }

    /// A response GitHub refused with.
    pub(super) fn status(status: u16, headers: &HeaderMap) -> Self {
        let error = GitHubError::refused(status, headers);
        let transient = match &error {
            GitHubError::RateLimited(wait) => status == 429 || wait.is_some(),
            _ => matches!(status, 408 | 500..=599),
        };
        Self { error, transient }
    }

    /// The wait before the next try, none when a limit asks for over `step`.
    pub(super) fn wait(&self, step: Option<Duration>) -> Option<Duration> {
        match &self.error {
            GitHubError::RateLimited(Some(RetryAfter(asked)))
                if step.is_some_and(|step| *asked > step) =>
            {
                None
            }
            _ => step,
        }
    }
}

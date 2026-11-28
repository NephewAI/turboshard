//! A failed try, and whether trying again could help.

use std::error::Error;
use std::iter;
use std::time::Duration;

use http::HeaderMap;
use hyper_util::client::legacy;

use super::{GitHubError, RetryAfter};

/// A failed try, and whether trying again could help.
pub(super) struct Refused {
    /// What to report if no try works.
    pub(super) error: GitHubError,
    /// True for a 5xx, 408, a rate limit that may clear, or a lost request.
    pub(super) transient: bool,
}

impl From<octocrab::Error> for Refused {
    fn from(error: octocrab::Error) -> Self {
        Self {
            transient: Self::is_transport(&error),
            error: error.into(),
        }
    }
}

impl Refused {
    /// Whether the error is the connection failing in a way that can pass.
    fn is_transport(error: &octocrab::Error) -> bool {
        // Only `Service` is the transport; the other errors are ours.
        let octocrab::Error::Service { source, .. } = error else {
            return false;
        };
        // A refused or unreachable connect will not clear in seconds.
        !iter::successors(Some::<&dyn Error>(source.as_ref()), |&cause| {
            cause.source()
        })
        .filter_map(|cause| cause.downcast_ref::<legacy::Error>())
        .any(legacy::Error::is_connect)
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

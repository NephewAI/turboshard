//! Why a call to GitHub failed.

use std::time::Duration;

use http::HeaderMap;
use thiserror::Error;

use super::ids::{Deadline, HttpStatus, RetryAfter, RunnerGroupName};

/// Why a response body could not be read whole.
#[derive(Debug, Error)]
pub enum BodyError {
    /// The body is larger than the call allows.
    #[error("the response body is larger than its limit")]
    TooLarge,
    /// The connection failed while the body was coming.
    #[error("the connection failed mid-body: {0}")]
    Read(octocrab::Error),
}

/// What can go wrong calling GitHub, after its retries.
#[derive(Debug, Error)]
pub enum GitHubError {
    /// The client could not be built, or the request never got an answer.
    #[error("GitHub did not answer: {0}")]
    Client(#[from] octocrab::Error),
    /// GitHub refused with a status that waiting will not fix.
    #[error("GitHub answered {0}")]
    Status(HttpStatus),
    /// GitHub asked to slow down, and for how long when it said.
    #[error("GitHub rate limited the request{}", wait_text(.0.as_ref()))]
    RateLimited(Option<RetryAfter>),
    /// The organization has no runner group by this name.
    #[error("no runner group named {0}")]
    NoSuchRunnerGroup(RunnerGroupName),
    /// A list's total count does not fit a count.
    #[error("a total count in GitHub's answer is out of range")]
    TotalOutOfRange,
    /// An answer was not the JSON turboshard expects.
    #[error("GitHub's answer is malformed: {0}")]
    Malformed(#[from] serde_json::Error),
    /// A request path or the API address is not a URI.
    #[error("not a URI: {0}")]
    BadUri(#[from] http::uri::InvalidUri),
    /// The system's root certificates could not be loaded.
    #[error("the system's root certificates could not be loaded: {0}")]
    Roots(#[from] std::io::Error),
    /// A response body could not be read, or was larger than its limit.
    #[error(transparent)]
    Body(#[from] BodyError),
    /// The call outran its deadline.
    #[error("GitHub took longer than {:?}", .0.0)]
    TimedOut(Deadline),
}

/// The wait a rate limit named, worded for the message.
fn wait_text(wait: Option<&RetryAfter>) -> String {
    wait.map_or_else(String::new, |RetryAfter(wait)| {
        format!(", wait {}s", wait.as_secs())
    })
}

/// What a rate-limited response asked for: `Retry-After`, in seconds.
fn retry_after(headers: &HeaderMap) -> Option<RetryAfter> {
    let seconds = headers.get("retry-after")?.to_str().ok()?;
    let seconds = seconds.trim().parse::<u64>().ok()?;
    Some(RetryAfter(Duration::from_secs(seconds)))
}

/// Whether GitHub says the limit is spent, whatever the status.
fn limit_spent(headers: &HeaderMap) -> bool {
    headers
        .get("x-ratelimit-remaining")
        .and_then(|left| left.to_str().ok())
        .and_then(|left| left.trim().parse::<u64>().ok())
        == Some(0)
}

impl GitHubError {
    /// Tells a rate limit from any other refusal.
    pub(super) fn refused(status: u16, headers: &HeaderMap) -> Self {
        let waited = retry_after(headers);
        let limited = status == 429
            || (status == 403 && (waited.is_some() || limit_spent(headers)));
        if limited {
            Self::RateLimited(waited)
        } else {
            Self::Status(HttpStatus(status))
        }
    }
}

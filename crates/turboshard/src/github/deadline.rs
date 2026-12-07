//! The helper that makes a call to GitHub give up after a deadline.

use std::future::Future;
use std::time::Duration;

use tokio::time::timeout;

use super::GitHubError;

/// Runs `call`, or fails with `TimedOut` once `deadline` passes.
pub(super) async fn run_with_deadline<T>(
    deadline: Duration,
    call: impl Future<Output = Result<T, GitHubError>>,
) -> Result<T, GitHubError> {
    timeout(deadline, call)
        .await
        .map_err(|_| GitHubError::TimedOut(deadline))?
}

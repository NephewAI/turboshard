//! One request to GitHub: retried when transient, then read whole.

use std::future::Future;

use backon::{ExponentialBuilder, Retryable};
use bytes::Bytes;
use http::{Method, Uri};
use tokio::time::timeout;

use super::limit::Limit;
use super::refused::Refused;
use super::{BackoffStart, Deadline, GitHub, GitHubError};

/// The most retries a request gets.
const RETRIES: usize = 2;

impl GitHub {
    /// Sends a request, retrying transient failures with exponential backoff.
    pub(super) async fn fetch(
        &self,
        method: Method,
        path: &str,
        limit: Limit,
    ) -> Result<Bytes, GitHubError> {
        let uri = path.parse::<Uri>()?;
        // octocrab's `_get` and `_post` keep `Retry-After`; typed calls do not.
        let BackoffStart(start) = self.backoff;
        // Its `HandleRateLimits` sleeps unbounded, so backon retries.
        let policy = ExponentialBuilder::default()
            .with_min_delay(start)
            .with_max_times(RETRIES);
        (|| self.once(&method, &uri, limit))
            .retry(policy)
            .when(|refused| refused.transient)
            .adjust(Refused::wait)
            .await
            .map_err(|refused| refused.error)
    }

    /// One try.
    async fn once(
        &self,
        method: &Method,
        uri: &Uri,
        limit: Limit,
    ) -> Result<Bytes, Refused> {
        let call = if *method == Method::POST {
            self.octo._post(uri.clone(), None::<&()>).await
        } else {
            self.octo._get(uri.clone()).await
        };
        let response = call.map_err(|error| Refused::of(error, &self.reach))?;
        let (parts, body) = response.into_parts();
        let status = parts.status.as_u16();
        if !parts.status.is_success() {
            return Err(Refused::status(status, &parts.headers));
        }
        let bytes = limit.read(body).await.map_err(|error| Refused {
            error: GitHubError::Body(error),
            transient: false,
        })?;
        Ok(bytes)
    }
}

impl Deadline {
    /// Runs `call`, or fails with `TimedOut` once the deadline passes.
    pub(super) async fn run<T>(
        self,
        call: impl Future<Output = Result<T, GitHubError>>,
    ) -> Result<T, GitHubError> {
        timeout(self.0, call)
            .await
            .map_err(|_| GitHubError::TimedOut(self))?
    }
}

//! One request to GitHub: retried when transient, then read whole.

use std::future::Future;
use std::time::Duration;

use backon::{ExponentialBuilder, Retryable};
use bytes::Bytes;
use http::{HeaderMap, Method, Uri};
use http_body_util::BodyExt;
use http_body_util::combinators::BoxBody;
use tokio::time::timeout;

use super::{
    BackoffStart, BodyError, Deadline, GitHub, GitHubError, RetryAfter,
};

/// The most retries a request gets.
const RETRIES: usize = 2;

/// The largest answer a call reads, zipballs aside.
const API_LIMIT: usize = 8 * 1024 * 1024;

/// The largest zipball a download reads.
const ZIPBALL_LIMIT: usize = 512 * 1024 * 1024;

/// How large an answer a request reads.
#[derive(Debug, Clone, Copy)]
pub(super) enum Limit {
    /// A JSON answer.
    Api,
    /// A repository archive.
    Zipball,
}

impl Limit {
    /// Reads `body` whole, or fails once it passes the limit.
    pub(super) async fn read(
        self,
        mut body: BoxBody<Bytes, octocrab::Error>,
    ) -> Result<Bytes, BodyError> {
        let mut held = Vec::new();
        while let Some(frame) = body.frame().await {
            let frame = frame.map_err(BodyError::Read)?;
            let Some(data) = frame.data_ref() else {
                continue;
            };
            if held.len().saturating_add(data.len()) > self.bytes() {
                return Err(BodyError::TooLarge);
            }
            held.extend_from_slice(data);
        }
        Ok(Bytes::from(held))
    }

    /// The most bytes the answer may hold.
    pub(super) fn bytes(self) -> usize {
        match self {
            Self::Api => API_LIMIT,
            Self::Zipball => ZIPBALL_LIMIT,
        }
    }
}

/// A failed try, and whether trying again could help.
pub(super) struct Refused {
    /// What to report if no try works.
    error: GitHubError,
    /// True for a 5xx, 408, a rate limit that may clear, or a lost connection.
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
    /// Whether the error is the connection failing, which can pass.
    fn is_transport(error: &octocrab::Error) -> bool {
        // Only `Service` is the transport; URI, header and serde errors are ours.
        matches!(error, octocrab::Error::Service { .. })
    }

    /// A response GitHub refused with.
    fn status(status: u16, headers: &HeaderMap) -> Self {
        let error = GitHubError::refused(status, headers);
        let transient = match &error {
            GitHubError::RateLimited(wait) => status == 429 || wait.is_some(),
            _ => matches!(status, 408 | 500..=599),
        };
        Self { error, transient }
    }

    /// The wait before the next try, none when a limit asks for more than `step`.
    fn wait(&self, step: Option<Duration>) -> Option<Duration> {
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

impl GitHub {
    /// Sends a request, retrying transient failures with exponential backoff.
    pub(super) async fn fetch(
        &self,
        method: Method,
        path: &str,
        limit: Limit,
    ) -> Result<Bytes, GitHubError> {
        let uri = path.parse::<Uri>()?;
        // octocrab's typed calls lose headers, but `_get` and `_post` keep `Retry-After`.
        let BackoffStart(start) = self.backoff;
        // Its `HandleRateLimits` sleeps unbounded and retries POSTs, so backon retries.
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
        let response = if *method == Method::POST {
            self.octo._post(uri.clone(), None::<&()>).await?
        } else {
            self.octo._get(uri.clone()).await?
        };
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

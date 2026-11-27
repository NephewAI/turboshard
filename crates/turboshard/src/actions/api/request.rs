//! One request to GitHub: retried when transient, then read whole.

use backon::{ExponentialBuilder, Retryable};
use bytes::Bytes;
use http::{Method, Uri};
use http_body_util::BodyExt;
use http_body_util::combinators::BoxBody;

use super::{BackoffStart, BodyError, GitHub, GitHubError};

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
    async fn read(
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
    fn bytes(self) -> usize {
        match self {
            Self::Api => API_LIMIT,
            Self::Zipball => ZIPBALL_LIMIT,
        }
    }
}

/// A failed try, and whether trying again could help.
struct Refused {
    /// What to report if no try works.
    error: GitHubError,
    /// True for a 5xx, 408 or 429, or a try that got no answer.
    transient: bool,
}

impl From<octocrab::Error> for Refused {
    fn from(error: octocrab::Error) -> Self {
        Self {
            error: error.into(),
            transient: true,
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
        let BackoffStart(start) = self.backoff;
        let policy = ExponentialBuilder::default()
            .with_min_delay(start)
            .with_max_times(RETRIES);
        (|| self.once(&method, &uri, limit))
            .retry(policy)
            .when(|refused| refused.transient)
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
            return Err(Refused {
                error: GitHubError::refused(status, &parts.headers),
                transient: matches!(status, 408 | 429 | 500..=599),
            });
        }
        let bytes = limit.read(body).await.map_err(|error| Refused {
            error: GitHubError::Body(error),
            transient: false,
        })?;
        Ok(bytes)
    }
}

//! A client's construction and its repository and token.

use std::time::Duration;

use http::header::USER_AGENT;
use octocrab::Octocrab;
use octocrab::service::middleware::retry::RetryConfig;

use super::{ApiUrl, GitHub, GitHubError, RepoSlug, Token};

/// The user agent every request carries.
const AGENT: &str = concat!("turboshard/", env!("CARGO_PKG_VERSION"));

/// The most retries a request gets.
const RETRIES: usize = 2;

/// The longest a connection may take to open.
const CONNECT: Duration = Duration::from_secs(10);

/// The longest a connection may stay silent while an answer is coming.
const READ: Duration = Duration::from_secs(30);

impl GitHub {
    /// A client for `repo` at `url`.
    pub fn new(
        url: &ApiUrl,
        repo: RepoSlug,
        token: Token,
    ) -> Result<Self, GitHubError> {
        let octo = Octocrab::builder()
            .base_uri(url)?
            .add_retry_config(RetryConfig::Simple(RETRIES))
            .set_connect_timeout(Some(CONNECT))
            .set_read_timeout(Some(READ))
            .add_header(USER_AGENT, AGENT.to_owned())
            .build()?
            .user_access_token(token.0)?;
        Ok(Self { octo, repo })
    }

    /// The same connection pool, for another repository.
    #[must_use]
    pub fn for_repo(&self, repo: RepoSlug) -> Self {
        Self {
            repo,
            ..self.clone()
        }
    }

    /// The same connection pool, signed in with another token.
    pub fn with_token(&self, token: Token) -> Result<Self, GitHubError> {
        Ok(Self {
            octo: self.octo.user_access_token(token.0)?,
            ..self.clone()
        })
    }

    /// The repository this run belongs to.
    #[must_use]
    pub fn repo(&self) -> &RepoSlug {
        &self.repo
    }
}

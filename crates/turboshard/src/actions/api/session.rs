//! A client's construction and its repository and token.

use std::time::Duration;

use octocrab::Octocrab;

use super::{ApiUrl, GitHub, GitHubError, RepoSlug, Token};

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
            .set_connect_timeout(Some(CONNECT))
            .set_read_timeout(Some(READ))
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

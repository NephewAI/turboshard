//! A client's construction and its repository and token.

use super::client::Stack;
use super::{ApiUrl, BackoffStart, GitHub, GitHubError, RepoSlug, Token};

impl GitHub {
    /// A client for `repo` at `url`, retrying with the production backoff.
    pub fn new(
        url: &ApiUrl,
        repo: RepoSlug,
        token: Token,
    ) -> Result<Self, GitHubError> {
        Self::with_backoff(url, repo, token, BackoffStart::PRODUCTION)
    }

    /// A client whose retries start their backoff at `backoff`.
    pub fn with_backoff(
        url: &ApiUrl,
        repo: RepoSlug,
        token: Token,
        backoff: BackoffStart,
    ) -> Result<Self, GitHubError> {
        let built = Stack::build(url)?;
        Ok(Self {
            octo: built.octo.user_access_token(token.0)?,
            reach: built.reach,
            repo,
            backoff,
        })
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

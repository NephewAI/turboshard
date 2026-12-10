//! The construction of a GitHub client with its timeouts, repository and token.

use std::sync::Arc;
use std::time::Duration;

use octocrab::Octocrab;
use secrecy::SecretString;

use super::{GitHubClient, GitHubError, RepoSlug};

/// The longest that a connection may take to open, in seconds.
const CONNECT: Duration = Duration::from_secs(10);

/// The longest that a connection may stay silent while an answer is coming, in
/// seconds.
const READ: Duration = Duration::from_secs(30);

impl GitHubClient {
    /// # New GitHub Client
    ///
    /// Builds a client for repository `repo` at the API address `url`, signed
    /// in with `token`.
    pub fn new(
        url: &str,
        repo: RepoSlug,
        token: SecretString,
    ) -> Result<Self, GitHubError> {
        let octo = Octocrab::builder()
            .base_uri(url)?
            .set_connect_timeout(Some(CONNECT))
            .set_read_timeout(Some(READ))
            .build()?
            .user_access_token(token)?;
        Ok(Self {
            octo,
            repo,
            groups: Arc::default(),
        })
    }

    /// # Client With Token
    ///
    /// Returns a client that shares this connection pool and repository but
    /// signs in with another token.
    pub fn with_token(&self, token: SecretString) -> Result<Self, GitHubError> {
        Ok(Self {
            octo: self.octo.user_access_token(token)?,
            groups: Arc::default(),
            ..self.clone()
        })
    }
}

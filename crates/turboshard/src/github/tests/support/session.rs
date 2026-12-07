//! The case's client, its port and its clean-up.

use httpmock::Mock;

use super::Failure;
use super::case::ApiCase;
use super::client::connect_test_client;
use crate::github::GitHubClient;
use crate::tests::support::MOCK_SERVER;
use secrecy::SecretString;

impl ApiCase {
    /// Takes the case's routes off the server, so later cases skip them.
    pub(crate) async fn close_case(&self) {
        let ids = self.routes.lock().map(|ids| ids.clone());
        for id in ids.unwrap_or_default() {
            Mock::new(id, &MOCK_SERVER).delete_async().await;
        }
    }

    /// A client of the case's runtime and repository, signed in with `token`.
    pub(crate) fn github_client(
        &self,
        token: &str,
    ) -> Result<GitHubClient, Failure> {
        let shared = connect_test_client(&MOCK_SERVER.base_url())?;
        let github = GitHubClient {
            repo: self.repo_slug(),
            ..shared
        };
        Ok(github.with_token(SecretString::from(token))?)
    }

    /// The host and port of the server, for redirects to another name.
    pub(crate) fn mock_port() -> u16 {
        MOCK_SERVER.port()
    }
}

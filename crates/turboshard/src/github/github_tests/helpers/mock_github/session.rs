//! The case's client, its port and its clean-up.

use httpmock::Mock;

use super::Failure;
use super::case::ApiCase;
use super::client::connect_test_client;
use crate::github::GitHubClient;
use crate::lib_tests::helpers::shared_mocks::MOCK_SERVER;
use secrecy::SecretString;

impl ApiCase {
    /// Removes the case's routes from the server, so later cases do not see
    /// them.
    pub(crate) async fn close_case(&self) {
        let ids = self.routes.lock().map(|ids| ids.clone());
        for id in ids.unwrap_or_default() {
            Mock::new(id, &MOCK_SERVER).delete_async().await;
        }
    }

    /// Builds a client on the case's runtime for its repository, signed in with
    /// `token`.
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

    /// Returns the host and port of the server, which redirects use to name
    /// another host.
    pub(crate) fn mock_port() -> u16 {
        MOCK_SERVER.port()
    }
}

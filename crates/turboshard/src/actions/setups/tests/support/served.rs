//! The one mock server of the process, serving archives GitHub's way.

use std::sync::LazyLock;

use httpmock::{Method, Mock, MockServer};

use crate::actions::api::{
    ApiUrl, BackoffStart, GitHub, Owner, RepoName, RepoSlug, Token,
};

/// The server every case of the process shares.
static SERVER: LazyLock<MockServer> = LazyLock::new(MockServer::start);

/// Archives served under a case's own owner name.
pub(in super::super) struct Served;

impl Served {
    /// Serves `body` as the archive of `owner/repo` at `sha`.
    pub(in super::super) async fn zipball(
        owner: &str,
        repo: &str,
        sha: &str,
        body: Vec<u8>,
    ) -> Mock<'static> {
        let path = format!("/repos/{owner}/{repo}/zipball/{sha}");
        SERVER
            .mock_async(|when, then| {
                when.method(Method::GET).path(path);
                then.status(200).body(body);
            })
            .await
    }

    /// A client of the server, for the case's owner.
    pub(in super::super) fn client(owner: &str) -> std::io::Result<GitHub> {
        let url: ApiUrl =
            SERVER.base_url().parse().map_err(std::io::Error::other)?;
        let repo = RepoSlug {
            owner: Owner(owner.to_owned()),
            name: RepoName("shared".to_owned()),
        };
        GitHub::with_backoff(
            &url,
            repo,
            Token("token".to_owned()),
            BackoffStart::NONE,
        )
        .map_err(std::io::Error::other)
    }
}

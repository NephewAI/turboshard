//! The mock server every case of the process shares.

use std::sync::LazyLock;

use httpmock::MockServer;

use super::TOKEN;
use crate::actions::api::{
    ApiUrl, BackoffStart, GitHub, Owner, RepoName, RepoSlug, Token,
};

/// The server every case of the process shares.
pub(super) static SERVER: LazyLock<MockServer> =
    LazyLock::new(MockServer::start);

/// Builds the clients, one per case, since a client lives on its runtime.
pub(super) struct Client;

impl Client {
    /// A client for `address`, whose retries do not wait.
    pub(super) fn at(address: &str) -> Result<GitHub, String> {
        let url = address
            .parse::<ApiUrl>()
            .map_err(|error| error.to_string())?;
        let repo = RepoSlug {
            owner: Owner("shared".to_owned()),
            name: RepoName("shared".to_owned()),
        };
        let token = Token(TOKEN.to_owned());
        GitHub::with_backoff(&url, repo, token, BackoffStart::NONE)
            .map_err(|error| error.to_string())
    }
}

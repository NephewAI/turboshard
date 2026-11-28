//! The mock server every case of the process shares.

use std::sync::LazyLock;

use httpmock::MockServer;

use super::TOKEN;
use crate::actions::api::{
    ApiUrl, BackoffStart, GitHub, RepoSlug, SlugError, Token,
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
        let repo: RepoSlug = "shared/shared"
            .parse()
            .map_err(|error: SlugError| error.to_string())?;
        let token = Token(TOKEN.to_owned());
        GitHub::with_backoff(&url, repo, token, BackoffStart::NONE)
            .map_err(|error| error.to_string())
    }
}

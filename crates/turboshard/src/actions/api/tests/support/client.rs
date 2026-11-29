//! The mock server every case of the process shares.

use std::sync::{LazyLock, Mutex};

use httpmock::MockServer;
use tokio::runtime::{Handle, Id};

use super::TOKEN;
use crate::actions::api::{
    ApiToken, ApiUrl, GitHubClient, RepoSlug, SlugError,
};

/// The server every case of the process shares.
pub(super) static SERVER: LazyLock<MockServer> =
    LazyLock::new(MockServer::start);

/// The shared client, and the runtime it was built on.
static CLIENT: Mutex<Option<BuiltClient>> = Mutex::new(None);

/// A client and the runtime it was built on.
struct BuiltClient {
    /// The runtime.
    runtime: Id,
    /// The client.
    client: GitHubClient,
}

/// Builds the client, once per runtime, since a client lives on its runtime.
pub(super) struct TestClient;

impl TestClient {
    /// A client for `address`.
    pub(super) fn client_at(address: &str) -> Result<GitHubClient, String> {
        let runtime = Handle::current().id();
        let mut slot = CLIENT.lock().map_err(|error| error.to_string())?;
        if let Some(built) = slot.as_ref()
            && built.runtime == runtime
        {
            return Ok(built.client.clone());
        }
        let client = Self::build_client(address)?;
        *slot = Some(BuiltClient {
            runtime,
            client: client.clone(),
        });
        Ok(client)
    }

    /// A new client for `address`.
    fn build_client(address: &str) -> Result<GitHubClient, String> {
        let url = address
            .parse::<ApiUrl>()
            .map_err(|error| error.to_string())?;
        let repo: RepoSlug = "shared/shared"
            .parse()
            .map_err(|error: SlugError| error.to_string())?;
        let token = ApiToken(TOKEN.to_owned());
        GitHubClient::new(&url, repo, token).map_err(|error| error.to_string())
    }
}

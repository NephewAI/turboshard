//! The mock server every case of the process shares.

use std::sync::{Mutex, PoisonError};

use tokio::runtime::{Handle, Id};

use super::{Failure, TOKEN};
use crate::actions::api::{ApiToken, ApiUrl, GitHubClient, RepoSlug};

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
    pub(super) fn client_at(address: &str) -> Result<GitHubClient, Failure> {
        let runtime = Handle::current().id();
        let mut slot = CLIENT.lock().unwrap_or_else(PoisonError::into_inner);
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
    fn build_client(address: &str) -> Result<GitHubClient, Failure> {
        let url = address.parse::<ApiUrl>()?;
        let repo: RepoSlug = "shared/shared".parse()?;
        let token = ApiToken(TOKEN.to_owned());
        Ok(GitHubClient::new(&url, repo, token)?)
    }
}

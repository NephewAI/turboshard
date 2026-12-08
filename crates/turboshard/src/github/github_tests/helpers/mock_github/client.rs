//! The mock server every case of the process shares.

use std::sync::{Mutex, PoisonError};

use tokio::runtime::{Handle, Id};

use super::{Failure, TOKEN};
use crate::github::{ApiUrl, GitHubClient};
use secrecy::SecretString;
use turboshard_setups::RepoSlug;

/// The shared client and the runtime that it was built on.
static CLIENT: Mutex<Option<BuiltClient>> = Mutex::new(None);

/// A client together with the runtime that it was built on.
struct BuiltClient {
    /// The runtime that the client was built on.
    runtime: Id,
    /// The GitHub client that talks to the mock server.
    client: GitHubClient,
}

/// A client for `address`, which is built once per runtime because a client
/// lives on its runtime.
pub(crate) fn connect_test_client(
    address: &str,
) -> Result<GitHubClient, Failure> {
    let runtime = Handle::current().id();
    let mut slot = CLIENT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(built) = slot.as_ref()
        && built.runtime == runtime
    {
        return Ok(built.client.clone());
    }
    let client = build_test_client(address)?;
    *slot = Some(BuiltClient {
        runtime,
        client: client.clone(),
    });
    Ok(client)
}

/// Builds a new client for `address`.
fn build_test_client(address: &str) -> Result<GitHubClient, Failure> {
    let url = address.parse::<ApiUrl>()?;
    let repo: RepoSlug = "shared/shared".parse()?;
    let token = SecretString::from(TOKEN);
    Ok(GitHubClient::new(&url, repo, token)?)
}

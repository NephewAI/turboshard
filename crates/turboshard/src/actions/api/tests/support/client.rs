//! The mock server every case of the process shares.

use std::sync::{LazyLock, Mutex};

use httpmock::MockServer;
use tokio::runtime::{Handle, Id};

use super::TOKEN;
use crate::actions::api::{
    ApiUrl, BackoffStart, GitHub, RepoSlug, SlugError, Token,
};

/// The server every case of the process shares.
pub(super) static SERVER: LazyLock<MockServer> =
    LazyLock::new(MockServer::start);

/// The shared client, and the runtime it was built on.
static CLIENT: Mutex<Option<Built>> = Mutex::new(None);

/// A client and the runtime it was built on.
struct Built {
    /// The runtime.
    runtime: Id,
    /// The client.
    client: GitHub,
}

/// Builds the client, once per runtime, since a client lives on its runtime.
pub(super) struct Client;

impl Client {
    /// A client for `address`, whose retries do not wait.
    pub(super) fn at(address: &str) -> Result<GitHub, String> {
        let runtime = Handle::current().id();
        let mut slot = CLIENT.lock().map_err(|error| error.to_string())?;
        if let Some(built) = slot.as_ref()
            && built.runtime == runtime
        {
            return Ok(built.client.clone());
        }
        let client = Self::build(address)?;
        *slot = Some(Built {
            runtime,
            client: client.clone(),
        });
        Ok(client)
    }

    /// A new client for `address`, whose retries do not wait.
    fn build(address: &str) -> Result<GitHub, String> {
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

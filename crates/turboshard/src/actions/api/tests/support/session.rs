//! The case's client, its port and its clean-up.

use httpmock::Mock;

use super::Failure;
use super::case::Case;
use super::client::{Client, SERVER};
use crate::actions::api::{GitHub, Token};

impl Case {
    /// Takes the case's routes off the server, so later cases skip them.
    pub(in crate::actions::api) async fn close(&self) {
        let ids = self.routes.lock().map(|ids| ids.clone());
        for id in ids.unwrap_or_default() {
            Mock::new(id, &SERVER).delete_async().await;
        }
    }

    /// A client of the case's runtime, for its repository and signed in with `token`.
    pub(in crate::actions::api) fn github(
        &self,
        token: &str,
    ) -> Result<GitHub, Failure> {
        let shared = Client::at(&SERVER.base_url()).map_err(Failure::Setup)?;
        let github = shared.for_repo(self.slug());
        Ok(github.with_token(Token(token.to_owned()))?)
    }

    /// The host and port of the server, for redirects to another name.
    pub(in crate::actions::api) fn port() -> u16 {
        SERVER.port()
    }
}

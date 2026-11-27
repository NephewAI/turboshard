//! The HTTP stack under octocrab: pooled, timed out, one user agent.

use std::sync::Arc;
use std::time::Duration;

use http::Uri;
use http::header::{HeaderValue, USER_AGENT};
use hyper_rustls::HttpsConnectorBuilder;
use hyper_timeout::TimeoutConnector;
use hyper_util::client::legacy::Client;
use hyper_util::rt::TokioExecutor;
use octocrab::service::middleware::base_uri::BaseUriLayer;
use octocrab::service::middleware::extra_headers::ExtraHeadersLayer;
use octocrab::{AuthState, Octocrab, OctocrabBuilder};
use tower::Layer;
use tower_http::follow_redirect::FollowRedirectLayer;

use super::{ApiUrl, GitHubError};

/// The user agent every request carries.
const AGENT: &str = concat!("turboshard/", env!("CARGO_PKG_VERSION"));

/// The longest a connection may take to open.
const CONNECT: Duration = Duration::from_secs(10);

/// The longest a connection may stay silent while an answer is coming.
const READ: Duration = Duration::from_secs(30);

/// Builds the octocrab client every call goes through.
pub(super) struct Stack;

impl Stack {
    /// A client for `url`, built from octocrab's own layers.
    pub(super) fn build(url: &ApiUrl) -> Result<Octocrab, GitHubError> {
        // octocrab's builder always sends `user-agent: octocrab`, then ours.
        let base = Uri::try_from(url.0.as_str())?;
        let https = HttpsConnectorBuilder::new()
            .with_native_roots()?
            .https_or_http()
            .enable_http1()
            .build();
        let mut timed = TimeoutConnector::new(https);
        timed.set_connect_timeout(Some(CONNECT));
        timed.set_read_timeout(Some(READ));
        let pool = Client::builder(TokioExecutor::new()).build(timed);
        let agent = vec![(USER_AGENT, HeaderValue::from_static(AGENT))];
        let stack = FollowRedirectLayer::new().layer(pool);
        let stack = ExtraHeadersLayer::new(Arc::new(agent)).layer(stack);
        let stack = BaseUriLayer::new(base).layer(stack);
        let built = OctocrabBuilder::new_empty()
            .with_service(stack)
            .with_auth(AuthState::None)
            .build();
        let Ok(octo) = built;
        Ok(octo)
    }
}

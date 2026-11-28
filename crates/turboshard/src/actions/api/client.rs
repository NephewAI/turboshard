//! The HTTP stack under octocrab: pooled, timed out, one user agent.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};
use std::time::Duration;

use futures::future::BoxFuture;
use http::Uri;
use http::header::{HeaderValue, USER_AGENT};
use hyper_rustls::HttpsConnectorBuilder;
use hyper_timeout::TimeoutConnector;
use hyper_util::client::legacy::{self, Client};
use hyper_util::rt::TokioExecutor;
use octocrab::service::middleware::base_uri::BaseUriLayer;
use octocrab::service::middleware::extra_headers::ExtraHeadersLayer;
use octocrab::{AuthState, Octocrab, OctocrabBuilder};
use tower::{Layer, Service};
use tower_http::follow_redirect::FollowRedirectLayer;

use super::{ApiUrl, GitHubError};

/// The user agent every request carries.
const AGENT: &str = concat!("turboshard/", env!("CARGO_PKG_VERSION"));

/// The longest a connection may take to open.
const CONNECT: Duration = Duration::from_secs(10);

/// The longest a connection may stay silent while an answer is coming.
const READ: Duration = Duration::from_secs(30);

/// Whether the API host refused the last connection; shared by every clone.
#[derive(Debug, Clone, Default)]
pub(super) struct Reachability(Arc<AtomicBool>);

impl Reachability {
    /// Notes whether `outcome` is a connect the host refused.
    fn note<T>(&self, outcome: &Result<T, legacy::Error>) {
        let refused = outcome
            .as_ref()
            .err()
            .is_some_and(legacy::Error::is_connect);
        self.0.store(refused, Ordering::Relaxed);
    }

    /// Whether the most recent call failed to connect.
    pub(super) fn refused(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// The connector under the stack, noting each call's connect outcome.
#[derive(Clone)]
struct Noted<S> {
    /// The pooled client.
    inner: S,
    /// Where the outcome goes.
    reach: Reachability,
}

impl<S, Req> Service<Req> for Noted<S>
where
    S: Service<Req, Error = legacy::Error>,
    S::Future: Send + 'static,
    S::Response: Send + 'static,
{
    type Response = S::Response;
    type Error = legacy::Error;
    type Future = BoxFuture<'static, Result<S::Response, legacy::Error>>;

    fn poll_ready(
        &mut self,
        cx: &mut Context<'_>,
    ) -> Poll<Result<(), legacy::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: Req) -> Self::Future {
        let reach = self.reach.clone();
        let call = self.inner.call(req);
        Box::pin(async move {
            let outcome = call.await;
            reach.note(&outcome);
            outcome
        })
    }
}

/// A built client and the reachability its connector reports.
pub(super) struct Built {
    /// The client every call goes through.
    pub(super) octo: Octocrab,
    /// Whether the host refused the last connection.
    pub(super) reach: Reachability,
}

/// Builds the octocrab client every call goes through.
pub(super) struct Stack;

impl Stack {
    /// A client for `url`, built from octocrab's own layers, and its reachability.
    pub(super) fn build(url: &ApiUrl) -> Result<Built, GitHubError> {
        // octocrab's builder always sends `user-agent: octocrab`, then ours.
        let base = Uri::try_from(url)?;
        let https = HttpsConnectorBuilder::new()
            .with_native_roots()?
            .https_or_http()
            .enable_http1()
            .build();
        let mut timed = TimeoutConnector::new(https);
        timed.set_connect_timeout(Some(CONNECT));
        timed.set_read_timeout(Some(READ));
        let pool = Client::builder(TokioExecutor::new()).build(timed);
        let reach = Reachability::default();
        let agent = vec![(USER_AGENT, HeaderValue::from_static(AGENT))];
        let noted = Noted {
            inner: pool,
            reach: reach.clone(),
        };
        let stack = FollowRedirectLayer::new().layer(noted);
        let stack = ExtraHeadersLayer::new(Arc::new(agent)).layer(stack);
        let stack = BaseUriLayer::new(base).layer(stack);
        let built = OctocrabBuilder::new_empty()
            .with_service(stack)
            .with_auth(AuthState::None)
            .build();
        let Ok(octo) = built;
        Ok(Built { octo, reach })
    }
}

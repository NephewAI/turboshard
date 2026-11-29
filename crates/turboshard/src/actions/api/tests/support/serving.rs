//! What a case's routes answer.

use std::time::Duration;

use httpmock::{Method, Mock, Then, When};

use super::case::Case;
use super::client::SERVER;

impl Case {
    /// Answers `path`; `spec` adds the rest.
    pub(in crate::actions::api) async fn route(
        &self,
        method: Method,
        path: &str,
        spec: impl FnOnce(When, Then),
    ) -> Mock<'static> {
        let mock = SERVER
            .mock_async(|when, then| {
                spec(when.method(method).path(path), then);
            })
            .await;
        if let Ok(mut routes) = self.routes.lock() {
            routes.push(mock.id);
        }
        mock
    }

    /// Answers a GET of `path` with `body`, as JSON.
    pub(in crate::actions::api) async fn serve(
        &self,
        path: &str,
        body: impl Into<String>,
    ) -> Mock<'static> {
        let body = body.into();
        self.route(Method::GET, path, |_, then| {
            then.status(200)
                .header("content-type", "application/json")
                .body(body);
        })
        .await
    }

    /// Answers a GET of `path` with `body`, to callers carrying `token` only.
    pub(in crate::actions::api) async fn serve_to(
        &self,
        path: &str,
        token: &str,
        body: impl Into<String>,
    ) -> Mock<'static> {
        let (body, bearer) = (body.into(), format!("Bearer {token}"));
        self.route(Method::GET, path, |when, then| {
            when.header("authorization", bearer);
            then.status(200).body(body);
        })
        .await
    }

    /// Answers `path` with `status` and a GitHub error body.
    pub(in crate::actions::api) async fn refuse(
        &self,
        method: Method,
        path: &str,
        status: u16,
    ) -> Mock<'static> {
        self.route(method, path, |_, then| {
            then.status(status)
                .header("content-type", "application/json")
                .body(r#"{"message":"refused"}"#);
        })
        .await
    }

    /// Answers `method` on `path` with `body` after `wait`.
    pub(in crate::actions::api) async fn serve_slowly(
        &self,
        method: Method,
        path: &str,
        wait: Duration,
        body: impl Into<String>,
    ) -> Mock<'static> {
        let body = body.into();
        self.route(method, path, |_, then| {
            then.status(200).body(body).delay(wait);
        })
        .await
    }
}

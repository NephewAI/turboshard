//! What a case's routes answer.

use std::time::Duration;

use httpmock::{Method, Mock, Then, When};

use super::case::ApiCase;
use crate::lib_tests::helpers::shared_mocks::MOCK_SERVER;

impl ApiCase {
    /// Answers `path` with the behavior that `spec` adds.
    pub(crate) async fn add_route(
        &self,
        method: Method,
        path: &str,
        spec: impl FnOnce(When, Then),
    ) -> Mock<'static> {
        let mock = MOCK_SERVER
            .mock_async(|when, then| {
                spec(when.method(method).path(path), then);
            })
            .await;
        if let Ok(mut routes) = self.routes.lock() {
            routes.push(mock.id);
        }
        mock
    }

    /// Answers a GET request of `path` with `body` as JSON.
    pub(crate) async fn serve_body(
        &self,
        path: &str,
        body: impl Into<String>,
    ) -> Mock<'static> {
        let body = body.into();
        self.add_route(Method::GET, path, |_, then| {
            then.status(200)
                .header("content-type", "application/json")
                .body(body);
        })
        .await
    }

    /// Answers a GET request of `path` with `body`, but only to callers that
    /// carry `token`.
    pub(crate) async fn serve_to(
        &self,
        path: &str,
        token: &str,
        body: impl Into<String>,
    ) -> Mock<'static> {
        let (body, bearer) = (body.into(), format!("Bearer {token}"));
        self.add_route(Method::GET, path, |when, then| {
            when.header("authorization", bearer);
            then.status(200).body(body);
        })
        .await
    }

    /// Answers `path` with `status` and a GitHub error body.
    pub(crate) async fn serve_refusal(
        &self,
        method: Method,
        path: &str,
        status: u16,
    ) -> Mock<'static> {
        self.add_route(method, path, |_, then| {
            then.status(status)
                .header("content-type", "application/json")
                .body(r#"{"message":"refused"}"#);
        })
        .await
    }

    /// Answers `method` on `path` with `body` once `wait` has passed.
    pub(crate) async fn serve_slowly(
        &self,
        method: Method,
        path: &str,
        wait: Duration,
        body: impl Into<String>,
    ) -> Mock<'static> {
        let body = body.into();
        self.add_route(method, path, |_, then| {
            then.status(200).body(body).delay(wait);
        })
        .await
    }
}

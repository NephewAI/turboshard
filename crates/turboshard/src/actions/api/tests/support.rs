//! One mock GitHub for the whole test process, each case under its own prefix.

use std::future::Future;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use httpmock::{Method, Mock, MockServer, Then, When};
use serde_json::Value;

use crate::actions::api::{
    ApiUrl, BackoffStart, GitHub, GitHubError, Owner, RepoName, RepoSlug, Token,
};

/// GitHub's example for listing an organization's runner groups.
pub(in crate::actions::api) const RUNNER_GROUPS: &str =
    include_str!("../fixtures/runner-groups.json");

/// GitHub's example for listing the runners of a runner group.
pub(in crate::actions::api) const RUNNERS_IN_GROUP: &str =
    include_str!("../fixtures/runners-in-group.json");

/// GitHub's example for listing an organization's runners.
pub(in crate::actions::api) const RUNNERS_FOR_ORG: &str =
    include_str!("../fixtures/runners-for-org.json");

/// GitHub's example for listing a repository's runners.
pub(in crate::actions::api) const RUNNERS_FOR_REPO: &str =
    include_str!("../fixtures/runners-for-repo.json");

/// GitHub's example for listing a repository's workflow runs.
pub(in crate::actions::api) const WORKFLOW_RUNS: &str =
    include_str!("../fixtures/workflow-runs.json");

/// GitHub's example for getting one workflow run.
pub(in crate::actions::api) const WORKFLOW_RUN: &str =
    include_str!("../fixtures/workflow-run.json");

/// The token a case's client signs in with unless a test says otherwise.
pub(in crate::actions::api) const TOKEN: &str = "run-token";

/// The server every case of the process shares.
static SERVER: LazyLock<MockServer> = LazyLock::new(MockServer::start);

/// How many cases have opened, which names the next prefix.
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// What fails a case before its assertions run.
#[derive(Debug, thiserror::Error)]
pub(in crate::actions::api) enum Failure {
    /// The mock server's address did not parse.
    #[error(transparent)]
    Url(#[from] url::ParseError),
    /// The client under test failed.
    #[error(transparent)]
    GitHub(#[from] GitHubError),
}

/// Runs an async case inside a bolero property on a multi-thread test.
pub(in crate::actions::api) struct Block;

impl Block {
    /// Drives `case` to completion from the property's sync closure.
    pub(in crate::actions::api) fn on<Case: Future>(
        case: Case,
    ) -> Case::Output {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(case)
        })
    }
}

/// A case's slice of the shared server.
pub(in crate::actions::api) struct Case {
    /// The path every route of the case lives under.
    prefix: String,
}

impl Case {
    /// A case with a prefix no other case uses.
    pub(in crate::actions::api) fn open() -> Self {
        let number = OPENED.fetch_add(1, Ordering::Relaxed);
        Self {
            prefix: format!("/case-{number}"),
        }
    }

    /// The case's own API address.
    pub(in crate::actions::api) fn url(&self) -> Result<ApiUrl, Failure> {
        let address = format!("{}{}", SERVER.base_url(), self.prefix);
        Ok(address.parse()?)
    }

    /// A client for `o/r` signed in with `token`, whose retries do not wait.
    pub(in crate::actions::api) fn github(
        &self,
        token: &str,
    ) -> Result<GitHub, Failure> {
        let repo = RepoSlug {
            owner: Owner("o".to_owned()),
            name: RepoName("r".to_owned()),
        };
        let token = Token(token.to_owned());
        let url = self.url()?;
        Ok(GitHub::with_backoff(&url, repo, token, BackoffStart::NONE)?)
    }

    /// The case's prefix, for routes that name their own host.
    pub(in crate::actions::api) fn prefix(&self) -> &str {
        &self.prefix
    }

    /// The host and port of the server, for redirects to another name.
    pub(in crate::actions::api) fn port() -> u16 {
        SERVER.port()
    }

    /// Answers `path` below the prefix; `spec` adds the rest.
    pub(in crate::actions::api) async fn route(
        &self,
        method: Method,
        path: &str,
        spec: impl FnOnce(When, Then),
    ) -> Mock<'static> {
        let full = format!("{}{path}", self.prefix);
        SERVER
            .mock_async(|when, then| {
                spec(when.method(method).path(full), then);
            })
            .await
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

    /// Answers `path` with an empty body and `status`.
    pub(in crate::actions::api) async fn refuse(
        &self,
        method: Method,
        path: &str,
        status: u16,
    ) -> Mock<'static> {
        self.route(method, path, |_, then| {
            then.status(status);
        })
        .await
    }

    /// Answers a GET of `path` with `body` after `wait`.
    pub(in crate::actions::api) async fn serve_slowly(
        &self,
        path: &str,
        wait: Duration,
        body: impl Into<String>,
    ) -> Mock<'static> {
        let body = body.into();
        self.route(Method::GET, path, |_, then| {
            then.status(200).body(body).delay(wait);
        })
        .await
    }
}

/// Builds the JSON a case serves from GitHub's examples.
pub(in crate::actions::api) struct Example;

impl Example {
    /// An example parsed as JSON.
    pub(in crate::actions::api) fn json(text: &str) -> Value {
        serde_json::from_str(text).unwrap_or(Value::Null)
    }

    /// The first element of an example's array under `key`.
    pub(in crate::actions::api) fn first(text: &str, key: &str) -> Value {
        Self::json(text)
            .get(key)
            .and_then(|items| items.get(0))
            .cloned()
            .unwrap_or(Value::Null)
    }

    /// `value` with each of `fields` set.
    pub(in crate::actions::api) fn with<const N: usize>(
        mut value: Value,
        fields: [(&str, Value); N],
    ) -> Value {
        if let Some(object) = value.as_object_mut() {
            let set = fields.into_iter();
            object.extend(set.map(|(key, field)| (key.to_owned(), field)));
        }
        value
    }

    /// A runner like the example's, with its own id and name.
    pub(in crate::actions::api) fn runner(number: usize, name: &str) -> Value {
        let runner = Self::first(RUNNERS_FOR_REPO, "runners");
        Self::with(
            runner,
            [("id", Value::from(number)), ("name", Value::from(name))],
        )
    }

    /// A list answer holding `items` under `key` out of `total`.
    pub(in crate::actions::api) fn list(
        key: &str,
        items: &[Value],
        total: usize,
    ) -> String {
        serde_json::json!({ "total_count": total, key: items }).to_string()
    }
}

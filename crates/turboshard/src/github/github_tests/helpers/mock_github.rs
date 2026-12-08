//! A case's slice of the shared mock GitHub, and the JSON it serves, derived
//! from GitHub's documented examples.

use std::time::Duration;

use httpmock::{Method, Mock, Then, When};
use secrecy::SecretString;
use serde_json::Value;
use turboshard_plan::RunnerState;
use turboshard_setups::RepoSlug;

use crate::github::{ApiUrl, GitHubClient};
pub(crate) use crate::lib_tests::helpers::RUN_TOKEN as TOKEN;
use crate::lib_tests::helpers::{MOCK_SERVER, open_case_number};
pub(crate) use crate::lib_tests::helpers::{
    RUNNER_GROUPS, RUNNERS, WORKFLOW_RUN, WORKFLOW_RUNS,
};

/// A case's slice of the shared server, which holds the repositories of one
/// owner.
pub(crate) struct ApiCase {
    /// The owner that every path of the case names.
    pub(crate) owner: String,
    /// The case's repository, as `owner/r`.
    slug: RepoSlug,
}

impl ApiCase {
    /// Opens a case with an owner that no other case uses.
    pub(crate) fn open_case() -> Self {
        let owner = format!("case-{}", open_case_number());
        let slug = format!("{owner}/r").parse().expect("a repository slug");
        Self { owner, slug }
    }

    /// Returns the case's repository, as `owner/r`.
    pub(crate) fn repo_slug(&self) -> RepoSlug {
        self.slug.clone()
    }

    /// Returns the path of the case's repository followed by `tail`.
    pub(crate) fn repo_path(&self, tail: &str) -> String {
        format!("/repos/{}/r{tail}", self.owner)
    }

    /// Returns the path of the case's organization followed by `tail`.
    pub(crate) fn org_path(&self, tail: &str) -> String {
        format!("/orgs/{}{tail}", self.owner)
    }

    /// Returns a path of the case that is neither a repository's nor an
    /// organization's.
    pub(crate) fn other_path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.owner)
    }

    /// Builds a client for the case's repository, signed in with `token`.
    pub(crate) fn github_client(&self, token: &str) -> GitHubClient {
        let url = MOCK_SERVER.base_url().parse::<ApiUrl>().expect("a URL");
        let token = SecretString::from(token);
        GitHubClient::new(&url, self.repo_slug(), token).expect("a client")
    }

    /// Returns the port of the server, which redirects use to name another
    /// host.
    pub(crate) fn mock_port() -> u16 {
        MOCK_SERVER.port()
    }

    /// Answers `path` with the behavior that `spec` adds.
    pub(crate) async fn add_route(
        &self,
        method: Method,
        path: &str,
        spec: impl FnOnce(When, Then),
    ) -> Mock<'static> {
        MOCK_SERVER
            .mock_async(|when, then| {
                spec(when.method(method).path(path), then);
            })
            .await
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

/// Returns the first element of the example's array under `key`.
pub(crate) fn take_first_example(text: &str, key: &str) -> Value {
    let example: Value = serde_json::from_str(text).expect("example JSON");
    example[key][0].clone()
}

/// Returns `value` with each of `fields` set.
pub(crate) fn set_example_fields<const N: usize>(
    mut value: Value,
    fields: [(&str, Value); N],
) -> Value {
    let object = value.as_object_mut().expect("an object");
    let set = fields.into_iter();
    object.extend(set.map(|(key, field)| (key.to_owned(), field)));
    value
}

/// Builds a runner like the example's, whose name is also its one label.
pub(crate) fn make_runner_example(number: usize, name: &str) -> Value {
    let runner = take_first_example(RUNNERS, "runners");
    let labels =
        serde_json::json!([{ "id": number, "name": name, "type": "custom" }]);
    set_example_fields(
        runner,
        [
            ("id", Value::from(number)),
            ("name", Value::from(name)),
            ("labels", labels),
        ],
    )
}

/// Builds a list answer that holds `items` under `key` out of `total` items.
pub(crate) fn make_list_answer(
    key: &str,
    items: &[Value],
    total: usize,
) -> String {
    serde_json::json!({ "total_count": total, key: items }).to_string()
}

/// Builds the example's first workflow run, numbered `id`, from the repository
/// `full_name`, or from a deleted one when that is `None`.
pub(crate) fn make_run_example(id: u64, full_name: Option<&str>) -> Value {
    let run = take_first_example(WORKFLOW_RUNS, "workflow_runs");
    let mut head = run["head_repository"].clone();
    head["full_name"] = Value::from(full_name);
    let head = full_name.map_or(Value::Null, |_| head);
    set_example_fields(
        run,
        [("id", Value::from(id)), ("head_repository", head)],
    )
}

/// Returns the labels of `runners`, in order.
pub(crate) fn list_labels(runners: Vec<RunnerState>) -> Vec<String> {
    let labels = runners.into_iter().flat_map(|runner| runner.labels);
    labels.map(|label| label.to_string()).collect()
}

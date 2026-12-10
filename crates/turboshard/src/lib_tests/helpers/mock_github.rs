//! The one mock GitHub and turbo cache of the process, a case's slice of them,
//! and GitHub's documented example answers.

use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use httpmock::{Method, Mock, MockServer, Then, When};
use secrecy::SecretString;
use serde_json::Value;
use turboshard_plan::RunnerState;
use turboshard_setups::RepoSlug;
use turboshard_turbo::CacheMock;

use crate::github::GitHubClient;

/// GitHub's documented example answer for listing an organization's runner
/// groups.
pub(crate) const RUNNER_GROUPS: &str =
    include_str!("../../github/fixtures/runner-groups.json");

/// GitHub's documented example answer for listing the runners of a group or a
/// repository.
pub(crate) const RUNNERS: &str =
    include_str!("../../github/fixtures/runners.json");

/// GitHub's documented example answer for listing a repository's workflow runs.
pub(crate) const WORKFLOW_RUNS: &str =
    include_str!("../../github/fixtures/workflow-runs.json");

/// GitHub's documented example answer for getting one workflow run.
pub(crate) const WORKFLOW_RUN: &str =
    include_str!("../../github/fixtures/workflow-run.json");

/// GitHub's documented example answer for listing the jobs of a workflow run.
pub(crate) const WORKFLOW_RUN_JOBS: &str =
    include_str!("../../github/fixtures/workflow-run-jobs.json");

/// The token that the run of a case carries unless a test says otherwise.
pub(crate) const TOKEN: &str = "run-token";

/// The mock server that the whole process shares, where each case runs under a
/// path prefix of its own.
static MOCK_SERVER: LazyLock<MockServer> = LazyLock::new(MockServer::start);

/// How many cases have opened in this process.
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// # Mock GitHub Case
///
/// A case's slice of the process's one mock GitHub and turbo cache. The number
/// is unique in the process and keeps the owner, package names and cache team
/// of concurrent cases apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MockGithub(pub(crate) usize);

impl MockGithub {
    /// Opens the next case.
    pub(crate) fn open_case() -> Self {
        Self(OPENED.fetch_add(1, Ordering::Relaxed))
    }

    /// Returns the base URL of the shared server.
    pub(crate) fn base_url() -> String {
        MOCK_SERVER.base_url()
    }

    /// Returns the port of the server, which redirects use to name another
    /// host.
    pub(crate) fn mock_port() -> u16 {
        MOCK_SERVER.port()
    }

    /// Returns the owner that every path of the case names.
    pub(crate) fn owner(self) -> String {
        format!("case-{}", self.0)
    }

    /// Returns the case's repository, as `owner/r`.
    pub(crate) fn repository_name(self) -> String {
        format!("{}/r", self.owner())
    }

    /// Returns the case's repository as a slug.
    pub(crate) fn repo_slug(self) -> RepoSlug {
        self.repository_name().parse().expect("a repository slug")
    }

    /// Returns the path of the case's repository followed by `tail`.
    pub(crate) fn repo_path(self, tail: &str) -> String {
        format!("/repos/{}/r{tail}", self.owner())
    }

    /// Returns the path of the case's organization followed by `tail`.
    pub(crate) fn org_path(self, tail: &str) -> String {
        format!("/orgs/{}{tail}", self.owner())
    }

    /// Returns a path of the case that is neither a repository's nor an
    /// organization's.
    pub(crate) fn other_path(self, tail: &str) -> String {
        format!("/{}{tail}", self.owner())
    }

    /// Builds a client for the case's repository, signed in with `token`.
    pub(crate) fn github_client(self, token: &str) -> GitHubClient {
        let token = SecretString::from(token);
        GitHubClient::new(&Self::base_url(), self.repo_slug(), token)
            .expect("a client")
    }

    /// Gives the cache team of this case.
    pub(crate) fn team_id(self) -> String {
        format!("team_case_{}", self.0)
    }

    /// Gives the `TURBO_*` values that make the cache mock treat the request as
    /// this case's team.
    pub(crate) fn turbo_team_values(self) -> Vec<(String, String)> {
        let vars = [
            ("TURBO_API", CacheMock::shared_instance().api_url()),
            ("TURBO_TEAMID", self.team_id()),
            ("TURBO_TOKEN", "expected_token".to_owned()),
        ];
        vars.into_iter()
            .map(|(name, value)| (String::from(name), value))
            .collect()
    }

    /// Gives the name of package `at` in this case's workspace.
    pub(crate) fn package_name(self, at: usize) -> String {
        format!("c{}-p{at}", self.0)
    }

    /// Answers whatever requests `spec` describes.
    pub(crate) fn serve_any(spec: impl FnOnce(When, Then)) -> Mock<'static> {
        MOCK_SERVER.mock(spec)
    }

    /// Answers `path` with the behavior that `spec` adds.
    pub(crate) fn serve_route(
        method: Method,
        path: &str,
        spec: impl FnOnce(When, Then),
    ) -> Mock<'static> {
        Self::serve_any(|when, then| {
            spec(when.method(method).path(path), then);
        })
    }

    /// Answers `path` as [`Self::serve_route`] does, from async code.
    pub(crate) async fn add_route(
        self,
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
        self,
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
        self,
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
        self,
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
        self,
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

/// Builds the example's first workflow run, numbered `id`, in `status`.
pub(crate) fn make_run_example_in(id: u64, status: &str) -> Value {
    let run = make_run_example(id, None);
    set_example_fields(run, [("status", Value::from(status))])
}

/// Builds the example's first job, numbered `id`, in `status` and asking for
/// `labels`.
pub(crate) fn make_job_example(
    id: u64,
    status: &str,
    labels: &[&str],
) -> Value {
    let job = take_first_example(WORKFLOW_RUN_JOBS, "jobs");
    set_example_fields(
        job,
        [
            ("id", Value::from(id)),
            ("status", Value::from(status)),
            ("labels", Value::from(labels)),
        ],
    )
}

/// Returns the labels of `runners`, in order.
pub(crate) fn list_labels(runners: Vec<RunnerState>) -> Vec<String> {
    let labels = runners.into_iter().flat_map(|runner| runner.labels);
    labels.map(|label| label.to_string()).collect()
}

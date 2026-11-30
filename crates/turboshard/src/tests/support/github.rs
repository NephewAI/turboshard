//! What a GitHub step sets, and the one mock GitHub a process shares.

use std::sync::LazyLock;

use httpmock::MockServer;

/// The process's one mock server, each case under an owner of its own.
pub(crate) static MOCK_SERVER: LazyLock<MockServer> =
    LazyLock::new(MockServer::start);

/// What a GitHub step sets, all parseable.
pub(crate) const GITHUB: [(&str, &str); 22] = [
    ("GITHUB_ACTIONS", "true"),
    ("GITHUB_REPOSITORY", "nephewai/turboshard"),
    ("GITHUB_API_URL", "https://api.github.com"),
    ("GITHUB_SERVER_URL", "https://github.com"),
    ("GITHUB_RUN_ID", "45812345678"),
    ("GITHUB_RUN_ATTEMPT", "2"),
    (
        "GITHUB_WORKFLOW_REF",
        "o/r/.github/workflows/ci.yml@refs/heads/main",
    ),
    ("GITHUB_EVENT_NAME", "pull_request"),
    ("GITHUB_EVENT_PATH", "/runner/event.json"),
    ("GITHUB_SHA", "d4f8ba57"),
    ("GITHUB_REF", "refs/pull/7/merge"),
    ("GITHUB_REF_NAME", "7/merge"),
    ("GITHUB_WORKSPACE", "/work"),
    ("GITHUB_OUTPUT", "/runner/output"),
    ("GITHUB_STEP_SUMMARY", "/runner/summary"),
    ("GITHUB_ENV", "/runner/env"),
    ("GITHUB_PATH", "/runner/path"),
    ("GITHUB_STATE", "/runner/state"),
    ("RUNNER_OS", "Linux"),
    ("RUNNER_ARCH", "X64"),
    ("RUNNER_TEMP", "/runner/temp"),
    ("RUNNER_TOOL_CACHE", "/runner/tools"),
];

/// A GitHub step's variables, with `more` in place of any of them.
pub(crate) fn hosted_step_variables(
    more: impl IntoIterator<Item = (String, String)>,
) -> Vec<(String, String)> {
    let base = GITHUB
        .iter()
        .map(|(name, value)| (String::from(*name), String::from(*value)));
    base.chain(more).collect()
}

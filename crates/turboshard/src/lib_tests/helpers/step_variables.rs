//! The variables that a GitHub step sets, shared by the unit tests and the
//! binary tests.

/// The variables that a GitHub step and the action's launcher set, each with
/// a value that parses.
pub(crate) const GITHUB: [(&str, &str); 24] = [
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
    ("GITHUB_JOB", "plan"),
    ("GITHUB_ACTION", "__run"),
    ("GITHUB_EVENT_NAME", "pull_request"),
    ("GITHUB_EVENT_PATH", "/runner/event.json"),
    ("GITHUB_SHA", "d4f8ba57"),
    ("GITHUB_REF", "refs/pull/7/merge"),
    ("GITHUB_REF_NAME", "7/merge"),
    ("GITHUB_WORKSPACE", "/work"),
    ("GITHUB_OUTPUT", "/runner/output"),
    ("GITHUB_STEP_SUMMARY", "/runner/summary"),
    ("GITHUB_PATH", "/runner/path"),
    ("RUNNER_OS", "Linux"),
    ("RUNNER_ARCH", "X64"),
    ("RUNNER_TEMP", "/runner/temp"),
    ("RUNNER_TOOL_CACHE", "/runner/tools"),
    ("TURBOSHARD_NODE", "node"),
    ("TURBOSHARD_ACTION_DIR", env!("TURBOSHARD_ACTION_DIR")),
];

//! Shared by the environment properties.

use crate::environment::{EnvironmentError, InputError};

/// Why a property's setup went wrong.
#[derive(Debug, thiserror::Error)]
pub enum CaseError {
    /// The environment didn't build.
    #[error(transparent)]
    Environment(#[from] EnvironmentError),
    /// The inputs didn't parse.
    #[error(transparent)]
    Input(#[from] InputError),
    /// JSON failed.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

/// What a GitHub step sets, all parseable.
pub const GITHUB: [(&str, &str); 22] = [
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

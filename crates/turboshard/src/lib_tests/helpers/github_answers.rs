//! GitHub's documented example answers, which the mock GitHub serves.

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

/// The token that the run of a case carries unless a test says otherwise.
pub(crate) const RUN_TOKEN: &str = "run-token";

//! One mock GitHub and one client for the whole test process.

use std::future::Future;

use turboshard_plan::RunnerState;

mod case;
mod client;
mod example;
mod redirect;
mod serving;
mod session;

pub(crate) use crate::lib_tests::helpers::shared_mocks::CaseError as Failure;
pub(crate) use case::ApiCase;
pub(crate) use example::{
    make_list_answer, make_run_example, make_runner_example,
    set_example_fields, set_head_repository, take_first_example,
};
pub(crate) use redirect::download_through_redirect;

/// GitHub's documented example answer for listing an organization's runner
/// groups.
pub(crate) const RUNNER_GROUPS: &str =
    include_str!("../../fixtures/runner-groups.json");

/// GitHub's documented example answer for listing the runners of a group or a
/// repository.
pub(crate) const RUNNERS: &str = include_str!("../../fixtures/runners.json");

/// GitHub's documented example answer for listing a repository's workflow runs.
pub(crate) const WORKFLOW_RUNS: &str =
    include_str!("../../fixtures/workflow-runs.json");

/// GitHub's documented example answer for getting one workflow run.
pub(crate) const WORKFLOW_RUN: &str =
    include_str!("../../fixtures/workflow-run.json");

/// The token that a case's client signs in with unless a test says otherwise.
pub(crate) const TOKEN: &str = "run-token";

/// Returns the labels of `runners`, in order.
pub(crate) fn list_labels(runners: Vec<RunnerState>) -> Vec<String> {
    let labels = runners.into_iter().flat_map(|runner| runner.labels);
    labels.map(|label| label.to_string()).collect()
}

/// Drives an async case to completion from the synchronous closure of a bolero
/// property.
pub(crate) fn block_on_case<ApiCase: Future>(case: ApiCase) -> ApiCase::Output {
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(case)
    })
}

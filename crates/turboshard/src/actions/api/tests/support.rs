//! One mock GitHub and one client for the whole test process.

use std::future::Future;

mod case;
mod client;
mod example;
mod redirect;
mod serving;
mod session;

pub(crate) use crate::tests::support::CaseError as Failure;
pub(crate) use case::ApiCase;
pub(crate) use example::{
    make_list_answer, make_run_example, make_runner_example,
    parse_example_json, set_example_fields, set_head_repository,
    take_first_example,
};
pub(crate) use redirect::download_through_redirect;

/// GitHub's example for listing an organization's runner groups.
pub(crate) const RUNNER_GROUPS: &str =
    include_str!("../fixtures/runner-groups.json");

/// GitHub's example for listing the runners of a runner group.
pub(crate) const RUNNERS_IN_GROUP: &str =
    include_str!("../fixtures/runners-in-group.json");

/// GitHub's example for listing an organization's runners.
pub(crate) const RUNNERS_FOR_ORG: &str =
    include_str!("../fixtures/runners-for-org.json");

/// GitHub's example for listing a repository's runners.
pub(crate) const RUNNERS_FOR_REPO: &str =
    include_str!("../fixtures/runners-for-repo.json");

/// GitHub's example for listing a repository's workflow runs.
pub(crate) const WORKFLOW_RUNS: &str =
    include_str!("../fixtures/workflow-runs.json");

/// GitHub's example for getting one workflow run.
pub(crate) const WORKFLOW_RUN: &str =
    include_str!("../fixtures/workflow-run.json");

/// The token a case's client signs in with unless a test says otherwise.
pub(crate) const TOKEN: &str = "run-token";

/// Drives an async case to completion from a bolero property's sync closure.
pub(crate) fn block_on_case<ApiCase: Future>(case: ApiCase) -> ApiCase::Output {
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(case)
    })
}

//! One mock GitHub and one client for the whole test process.

use turboshard_plan::RunnerState;

mod case;
mod client;
mod example;
mod redirect;
mod serving;
mod session;

pub(crate) use crate::lib_tests::helpers::CaseError as Failure;
pub(crate) use crate::lib_tests::helpers::block_on_case;
pub(crate) use crate::lib_tests::helpers::{
    RUN_TOKEN as TOKEN, RUNNER_GROUPS, RUNNERS, WORKFLOW_RUN, WORKFLOW_RUNS,
};
pub(crate) use case::ApiCase;
pub(crate) use example::{
    make_list_answer, make_run_example, make_runner_example,
    set_example_fields, set_head_repository, take_first_example,
};
pub(crate) use redirect::download_through_redirect;

/// Returns the labels of `runners`, in order.
pub(crate) fn list_labels(runners: Vec<RunnerState>) -> Vec<String> {
    let labels = runners.into_iter().flat_map(|runner| runner.labels);
    labels.map(|label| label.to_string()).collect()
}

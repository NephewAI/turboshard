//! The helpers that the tests of this module share.

pub(crate) mod capture;
mod case_number;
mod case_runtime;
pub(crate) mod failed_plan;
pub(crate) mod github;
mod github_answers;
pub(crate) mod levels;
pub(crate) mod step_variables;
pub(crate) mod stopped;

pub(crate) use case_number::open_case_number;
pub(crate) use case_runtime::{block_on_case, run_case_on_runtime};
pub(crate) use github_answers::{
    RUN_TOKEN, RUNNER_GROUPS, RUNNERS, WORKFLOW_RUN, WORKFLOW_RUNS,
};

pub(crate) use capture::CaptureBuffer;
pub(crate) use failed_plan::fail_plan_at;
pub(crate) use github::{MOCK_SERVER, hosted_step_variables};
pub(crate) use levels::generate_log_levels;
pub(crate) use step_variables::GITHUB;
pub(crate) use stopped::StoppedBlocks;

/// The error that a property's setup returns when it goes wrong.
pub type CaseError = bolero::bolero_engine::Error;

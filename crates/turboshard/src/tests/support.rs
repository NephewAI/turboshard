//! The cap on how many generated cases a heavy property runs.

mod budget;
mod capture;
mod failed_plan;
mod github;
mod levels;
mod step_variables;
mod stopped;

pub(crate) use budget::CaseBudget;
pub(crate) use capture::CaptureBuffer;
pub(crate) use failed_plan::fail_plan_at;
pub(crate) use github::{MOCK_SERVER, hosted_step_variables};
pub(crate) use levels::generate_log_levels;
pub(crate) use step_variables::GITHUB;
pub(crate) use stopped::StoppedBlocks;

/// Why a property's setup went wrong.
pub type CaseError = bolero::bolero_engine::Error;

//! The cap on how many generated cases a heavy property runs.

mod budget;
mod capture;
mod failed_plan;
mod github;
mod stopped;

pub(crate) use budget::CaseBudget;
pub(crate) use capture::CaptureBuffer;
pub(crate) use failed_plan::{fail_plan_at, install_report_hook};
pub(crate) use github::{GITHUB, MOCK_SERVER, hosted_step_variables};
pub(crate) use stopped::StoppedBlocks;

/// Why a property's setup went wrong.
pub type CaseError = bolero::bolero_engine::Error;

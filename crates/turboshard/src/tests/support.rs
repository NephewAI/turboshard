//! The cap on how many generated cases a heavy property runs.

mod budget;
mod capture;
mod github;
mod stopped;

pub(crate) use budget::{CaseBudget, CaseCount};
pub(crate) use capture::CaptureBuffer;
pub(crate) use github::{GITHUB, hosted_step_variables};
pub(crate) use stopped::StoppedBlocks;

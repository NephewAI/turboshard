//! The cap on how many generated cases a heavy property runs.

mod budget;
mod capture;
mod github;
mod stopped;

pub(crate) use budget::{Budget, Cases};
pub(crate) use capture::Capture;
pub(crate) use github::{GITHUB, hosted};
pub(crate) use stopped::Stopped;

//! The cap on how many generated cases a heavy property runs.

mod budget;
mod stopped;

pub(crate) use budget::{Budget, Cases};
pub(crate) use stopped::Stopped;

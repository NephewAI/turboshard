//! The cap on how many generated cases a heavy property runs.

mod block;
mod budget;
mod helper;
mod stopped;

pub(crate) use block::Block;
pub(crate) use budget::{Budget, Cases};
pub(crate) use helper::find_expression_helper;
pub(crate) use stopped::Stopped;

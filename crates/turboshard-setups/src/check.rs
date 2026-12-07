//! The checks a plan makes before any shard runs.

mod actions;
mod checker;
mod error;
mod owners;
mod place;
mod plan;
pub(crate) mod recipe;
mod scan;
mod steps;
pub(crate) mod waits;

pub use error::{CheckError, CheckErrors};
pub use plan::SetupPlan;

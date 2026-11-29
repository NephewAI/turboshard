//! The checks a plan makes before any shard runs.

mod actions;
mod checker;
mod error;
mod ownership;
mod place;
mod plan;
mod problem;
mod scan;
mod steps;

pub use error::{CheckError, CheckErrors};
pub use plan::SetupPlan;
pub use problem::{Problem, Suggestion};

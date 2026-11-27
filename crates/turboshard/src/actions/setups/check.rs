//! The checks a plan makes before any shard runs.

mod actions;
mod checker;
mod composite;
mod error;
mod findings;
mod ownership;
mod pinning;
mod place;
mod plan;
mod prepared;
mod problem;
mod scan;

pub use error::{CheckError, CheckErrors};
pub use plan::SetupPlan;
pub use problem::{Problem, Suggestion};

//! This module holds the static checks that run on a plan's setups before any
//! shard starts.

mod actions;
mod checker;
mod error;
mod owners;
mod place;
pub(crate) mod plan;
pub(crate) mod recipe;
mod scan;
mod steps;
pub(crate) mod waits;

pub use error::{CheckError, CheckErrors};
pub use plan::SetupPlan;

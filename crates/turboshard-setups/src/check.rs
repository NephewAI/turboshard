//! The checks a plan makes before any shard runs.

mod action_checks;
mod check_error;
mod check_place;
mod invalid_setup_error;
mod owner_checks;
mod setup_checker;
mod setup_plan;
mod step_checks;
mod step_scan;

pub use check_error::{CheckError, CheckErrors};
pub use invalid_setup_error::InvalidSetupError;
pub use setup_plan::SetupPlan;

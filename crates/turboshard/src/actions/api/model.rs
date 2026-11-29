//! What GitHub's answers hold, as the rest of turboshard reads them.

mod query;
mod run;
mod runner;

pub use query::RunQuery;
pub use run::{RunStatus, UpdatedAt, WorkflowRun};
pub use runner::{RunnerActivity, RunnerPresence, RunnerRecord, RunnerState};

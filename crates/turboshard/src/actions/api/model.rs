//! What GitHub's answers hold, as the rest of turboshard reads them.

mod query;
mod run;

pub use query::{NewestRuns, RunQuery};
pub use run::WorkflowRun;

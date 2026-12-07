//! The typed models of GitHub's answers that the rest of turboshard reads.

mod query;
mod run;

pub use query::{NewestRuns, RunQuery};
pub use run::WorkflowRun;

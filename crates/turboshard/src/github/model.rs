//! The typed models of GitHub's answers that the rest of turboshard reads.

mod pull;
mod query;
mod run;

pub use pull::PullNumber;
pub use query::{NewestRuns, RunQuery};
pub use run::WorkflowRun;

//! What GitHub's answers hold, as the rest of turboshard reads them.

use bytes::Bytes;

mod query;
mod run;
mod runner;

pub use query::RunQuery;
pub use run::{RunStatus, UpdatedAt, WorkflowRun};
pub use runner::{Activity, Presence, Runner, RunnerState};

/// A repository's archive at a commit, as a zip file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Zipball(pub Bytes);

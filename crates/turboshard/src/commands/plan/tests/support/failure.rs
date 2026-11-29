//! What fails a case before its assertions run.

use crate::actions::protocol::{ProtocolError, SourcePlace};
use crate::commands::{PlanFailure, SetupProblems};
use crate::environment::{EnvironmentError, InputError};
use crate::turbo::shard::ShardError;

/// A failure of the harness or of the plan.
#[derive(Debug, thiserror::Error)]
pub(in crate::commands::plan::tests) enum Failure {
    /// The disk refused.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// A path was not absolute.
    #[error(transparent)]
    Path(#[from] turbopath::PathError),
    /// The environment did not build.
    #[error(transparent)]
    Environment(#[from] EnvironmentError),
    /// The inputs did not read.
    #[error(transparent)]
    Input(#[from] InputError),
    /// The plan failed.
    #[error(transparent)]
    Plan(#[from] PlanFailure),
    /// The cache failed.
    #[error(transparent)]
    Cache(#[from] crate::turbo::cache::CacheError),
    /// A shard failed to run.
    #[error(transparent)]
    Shard(#[from] ShardError),
    /// A file wasn't the JSON expected.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// The outputs file didn't read.
    #[error(transparent)]
    Outputs(#[from] ProtocolError),
    /// A command exited unsuccessfully.
    #[error("`{0}` failed")]
    Command(String),
    /// An expected value wasn't there.
    #[error("missing {0}")]
    Missing(&'static str),
}

/// Where the failure points into a file, if it does.
pub(in crate::commands::plan::tests) fn placed(
    failure: &PlanFailure,
) -> Option<SourcePlace> {
    match failure {
        PlanFailure::Config(error) => error.location(),
        PlanFailure::Setups(SetupProblems(problems)) => {
            problems.first().map(|first| first.at.clone())
        }
        PlanFailure::Tagged(problem) => problem.at.clone(),
        _ => None,
    }
}

//! What fails a case before its assertions run.

use crate::commands::{LocatedCheckErrors, PlanCommandError};
pub(crate) use crate::tests::support::CaseError as Failure;
use turboshard_setups::protocol::SourcePlace;

/// Where the failure points into a file, if it does.
pub(crate) fn find_failure_place(
    failure: &PlanCommandError,
) -> Option<SourcePlace> {
    match failure {
        PlanCommandError::Config(error) => error.source_place(),
        PlanCommandError::Setups(LocatedCheckErrors(problems)) => {
            problems.first().map(|first| first.at.clone())
        }
        PlanCommandError::Tagged(problem) => problem.at.clone(),
        _ => None,
    }
}

/// A plan's own failure inside, the harness's outside.
pub(crate) type Attempt<T> = Result<Result<T, PlanCommandError>, Failure>;

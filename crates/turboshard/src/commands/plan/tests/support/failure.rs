//! What fails a case before its assertions run.

use crate::commands::{PlanFailure, SetupProblems};
pub(crate) use crate::tests::support::CaseError as Failure;
use turboshard_setups::protocol::SourcePlace;

/// Where the failure points into a file, if it does.
pub(crate) fn placed(failure: &PlanFailure) -> Option<SourcePlace> {
    match failure {
        PlanFailure::Config(error) => error.source_place(),
        PlanFailure::Setups(SetupProblems(problems)) => {
            problems.first().map(|first| first.at.clone())
        }
        PlanFailure::Tagged(problem) => problem.at.clone(),
        _ => None,
    }
}

/// A plan's own failure inside, the harness's outside.
pub(crate) type Attempt<T> = Result<Result<T, PlanFailure>, Failure>;

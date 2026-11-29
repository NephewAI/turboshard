//! What fails a case before its assertions run.

use crate::actions::protocol::SourcePlace;
use crate::commands::tests::support as shared;
use crate::commands::{PlanFailure, SetupProblems};
pub(in crate::commands::plan::tests) use shared::CaseError as Failure;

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

/// A plan's own failure inside, the harness's outside.
pub(in crate::commands::plan::tests) type Attempt<T> =
    Result<Result<T, PlanFailure>, Failure>;

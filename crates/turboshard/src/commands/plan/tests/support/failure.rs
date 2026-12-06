//! What fails a case before its assertions run.

use crate::commands::PlanCommandError;
use crate::diagnostic_report::DiagnosticReport;
pub(crate) use crate::tests::support::CaseError as Failure;
use turboshard_setups::protocol::RunAnnotation;

/// Where the failure points into a file, if it does: its first annotation.
pub(crate) fn find_failure_place(
    failure: &PlanCommandError,
) -> Option<RunAnnotation> {
    DiagnosticReport(failure)
        .to_annotations()
        .into_iter()
        .next()
}

/// A plan's own failure inside, the harness's outside.
pub(crate) type Attempt<T> = Result<Result<T, PlanCommandError>, Failure>;

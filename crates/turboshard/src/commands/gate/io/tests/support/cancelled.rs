//! The verdict of cancelled jobs, with the newer-run lookup through the I/O.

use super::CaseError;
use crate::commands::gate::{GateIo, GateVerdict, JobResult, JobResults};
use crate::commands::tests::support::mock::run_case_on_runtime;

/// The verdict of two cancelled jobs, asking `io` for a newer run.
pub(crate) fn judge_cancelled_jobs(
    io: GateIo<'_>,
) -> Result<GateVerdict, CaseError> {
    let results = JobResults(vec![JobResult::Cancelled; 2]);
    let lookup = async || io.find_newer_run().await;
    let judged = GateVerdict::judge_jobs(&results, JobResult::Success, lookup);
    Ok(run_case_on_runtime(judged)??)
}

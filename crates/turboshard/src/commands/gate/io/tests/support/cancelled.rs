//! The verdict of cancelled jobs, with the newer-run lookup through the I/O.

use super::CaseError;
use crate::commands::gate::{GateIo, JobResult, JobResults, Verdict};
use crate::commands::tests::support::mock::RuntimeBlock;

/// The verdict of two cancelled jobs, asking `io` for a newer run.
pub(crate) fn cancelled_verdict(io: GateIo<'_>) -> Result<Verdict, CaseError> {
    let results = JobResults(vec![JobResult::Cancelled; 2]);
    let lookup = async || io.find_newer_run().await;
    let judged = Verdict::judge_jobs(&results, JobResult::Success, lookup);
    Ok(RuntimeBlock::run_case(judged)??)
}

//! Printing and counting job results.

use rstest::rstest;

use super::{JobCount, JobResult};

#[rstest]
#[case::success(JobResult::Success, "success")]
#[case::failure(JobResult::Failure, "failure")]
#[case::cancelled(JobResult::Cancelled, "cancelled")]
#[case::skipped(JobResult::Skipped, "skipped")]
fn a_job_result_reads_as_it_prints(
    #[case] result: JobResult,
    #[case] text: &str,
) {
    assert_eq!(result.to_string(), text);
    let json = serde_json::to_string(&result).unwrap();
    assert_eq!(json, format!("\"{text}\""));
}

#[rstest]
#[case::none(0, "0 jobs")]
#[case::one(1, "1 job")]
#[case::two(2, "2 jobs")]
#[case::many(30, "30 jobs")]
fn a_job_count_says_one_job_or_n_jobs(
    #[case] count: usize,
    #[case] said: &str,
) {
    assert_eq!(JobCount(count).to_string(), said);
}

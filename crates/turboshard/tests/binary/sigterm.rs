//! The binary and SIGTERM: no task process may outlive a cancelled job.

use rstest::rstest;

use crate::helpers::binary_runner::sigterm::TerminationCase;

#[rstest]
#[case::first_build(0, "build")]
#[case::first_test(0, "test")]
#[case::second_build(1, "build")]
#[case::second_test(1, "test")]
fn sigterm_to_a_shard_stops_its_task_processes_within_30_seconds(
    #[case] package: u8,
    #[case] script: &'static str,
) {
    let outcome = TerminationCase { package, script }.run_case();
    assert!(outcome.is_ok(), "{outcome:?}");
}

//! Installing the terminal logger.

use rstest::rstest;

use super::TerminalLogger;

#[rstest]
#[case::once(1)]
#[case::twice(2)]
#[case::three_times(3)]
fn installing_any_number_of_times_leaves_turbos_global_logger_set(
    #[case] times: usize,
) {
    let installs = (0..times).map(|_| TerminalLogger::default());
    installs.for_each(TerminalLogger::install_globally);
    assert!(turborepo_log::global_logger().is_some());
}

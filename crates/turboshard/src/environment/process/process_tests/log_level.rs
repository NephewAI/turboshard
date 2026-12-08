//! The log level read at startup.

use rstest::rstest;
use tracing_subscriber::filter::LevelFilter;

use crate::environment::ProcessEnvironment;
use crate::lib_tests::helpers::hosted_step_variables;

#[rstest]
#[case::nothing_set(&[], LevelFilter::WARN)]
#[case::runner_debug(&[("RUNNER_DEBUG", "1")], LevelFilter::DEBUG)]
#[case::runner_debug_off(&[("RUNNER_DEBUG", "0")], LevelFilter::WARN)]
#[case::named_level(&[("TURBOSHARD_LOG", "info")], LevelFilter::INFO)]
#[case::named_in_capitals(&[("TURBOSHARD_LOG", "TRACE")], LevelFilter::TRACE)]
#[case::named_beats_debug(
    &[("RUNNER_DEBUG", "1"), ("TURBOSHARD_LOG", "error")],
    LevelFilter::ERROR
)]
fn the_log_level_is_turboshard_log_else_debug_under_runner_debug_else_warn(
    #[case] given: &[(&str, &str)],
    #[case] expected: LevelFilter,
) {
    let pairs = given
        .iter()
        .map(|(name, value)| (String::from(*name), String::from(*value)));
    let environment =
        ProcessEnvironment::from_pairs(hosted_step_variables(pairs)).unwrap();
    assert_eq!(environment.log, expected);
}

//! Scenarios of the contexts built for setups and plan hooks, and of the wait
//! for a deferred plan that the environment sets.

use std::time::Duration;

use rstest::rstest;
use serde_json::Value;

use crate::environment::{EnvironmentError, ProcessEnvironment};
use crate::lib_tests::helpers::GITHUB;

/// Reads the hosted-step variables with `more` added.
fn read_with(
    more: &[(&str, &str)],
) -> Result<ProcessEnvironment, EnvironmentError> {
    let base = GITHUB
        .iter()
        .map(|(name, value)| (String::from(*name), String::from(*value)));
    let more = more
        .iter()
        .map(|(name, value)| (String::from(*name), String::from(*value)));
    ProcessEnvironment::from_pairs(base.chain(more))
}

#[test]
fn plain_contexts_build_from_the_hosted_step_variables() {
    let environment = read_with(&[]).unwrap();
    assert!(environment.build_plain_contexts(Value::Null).is_ok());
}

#[rstest]
#[case::unset(&[], Some(120))]
#[case::in_seconds(&[("TURBOSHARD_DEFER_WAIT", "7")], Some(7))]
#[case::not_a_number(&[("TURBOSHARD_DEFER_WAIT", "soon")], None)]
fn the_wait_for_a_deferred_plan_is_set_in_seconds_or_is_two_minutes(
    #[case] more: &[(&str, &str)],
    #[case] seconds: Option<u64>,
) {
    let read = read_with(more).map(|environment| environment.defer_wait);
    assert_eq!(read.ok(), seconds.map(Duration::from_secs));
}

//! Scenarios of the contexts built for setups and plan hooks.

use serde_json::Value;

use crate::environment::ProcessEnvironment;
use crate::lib_tests::helpers::GITHUB;

#[test]
fn plain_contexts_build_from_the_hosted_step_variables() {
    let pairs = GITHUB
        .iter()
        .map(|(name, value)| (String::from(*name), String::from(*value)));
    let environment = ProcessEnvironment::from_pairs(pairs).unwrap();
    assert!(environment.build_plain_contexts(Value::Null).is_ok());
}

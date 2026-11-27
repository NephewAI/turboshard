//! Properties of the injected fault.

use bolero::check;

use super::Fault;
use crate::environment::{Environment, VarName, VarValue};

#[test]
fn the_test_fault_is_read_from_its_variable_and_nothing_else_names_one() {
    check!().with_type::<Option<String>>().for_each(|value| {
        let pairs = value.iter().map(|v| {
            (
                VarName::from("TURBOSHARD_TEST_FAULT"),
                VarValue::from(v.as_str()),
            )
        });
        let built = Environment::from_pairs(pairs);
        let panics = value.as_deref() == Some("panic");
        let expected = match (value.is_some(), panics) {
            (false, _) => Some(Fault::None),
            (true, true) => Some(Fault::Panic),
            (true, false) => None,
        };
        assert_eq!(built.ok().map(|environment| environment.fault), expected);
    });
}

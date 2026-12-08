//! Properties of the colour choice.

use bolero::check;

use crate::environment::{NoColor, ProcessEnvironment};
use crate::lib_tests::helpers::shared_mocks::CaseError;
use crate::lib_tests::helpers::shared_mocks::hosted_step_variables;

#[test]
fn no_color_asks_for_plain_text_only_when_it_is_set_and_not_empty() {
    check!().with_type::<Option<String>>().for_each(|value| {
        let pairs = value
            .iter()
            .map(|v| (String::from("NO_COLOR"), String::from(v.as_str())));
        let environment =
            ProcessEnvironment::from_pairs(hosted_step_variables(pairs))?;
        let asked = value.as_ref().is_some_and(|v| !v.is_empty());
        let expected = if asked {
            NoColor::Requested
        } else {
            NoColor::Unset
        };
        assert_eq!(environment.no_color, expected);
        Ok::<(), CaseError>(())
    });
}

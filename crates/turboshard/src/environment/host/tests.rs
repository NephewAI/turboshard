//! Properties of the host and colour choices.

use bolero::check;

use super::{Host, NoColor};
use crate::environment::tests::support::CaseError;
use crate::environment::{Environment, VarName, VarValue};

#[test]
fn no_color_asks_for_plain_text_only_when_it_is_set_and_not_empty() {
    check!().with_type::<Option<String>>().for_each(|value| {
        let pairs = value
            .iter()
            .map(|v| (VarName::from("NO_COLOR"), VarValue::from(v.as_str())));
        let environment = Environment::from_pairs(pairs)?;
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

#[test]
fn only_the_text_true_names_github_as_the_host() {
    check!().with_type::<Option<String>>().for_each(|value| {
        let expected = if value.as_deref() == Some("true") {
            Host::Github
        } else {
            Host::Local
        };
        assert_eq!(Host::of(value.as_deref()), expected);
    });
}

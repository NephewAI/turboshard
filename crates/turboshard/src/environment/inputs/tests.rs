//! Properties of the inputs parsed from the environment.

mod modes;

use bolero::check;
use bolero_generator::TypeGenerator;
use serde::Deserialize;

use super::{FieldError, InputError, InputName, InputValue, Inputs, JsonInput};
use crate::environment::tests::support::CaseError;
use crate::environment::{Environment, VarName, VarValue};

/// A command's inputs, as a command would declare them.
#[derive(Debug, Clone, PartialEq, Deserialize, TypeGenerator)]
#[serde(rename_all = "kebab-case")]
struct Sample {
    /// A plain string, kept as it is.
    name: String,
    /// A number that may be empty.
    defer_to: Option<u32>,
    /// A number with a longer name.
    max_runners: u16,
    /// A flag.
    force: bool,
    /// A signed number.
    offset: i32,
}

/// An input holding a JSON list.
#[derive(Deserialize)]
struct Holder {
    /// The list.
    list: JsonInput<Vec<u8>>,
}

#[test]
fn inputs_parse_back_from_their_variables_hyphens_and_all() {
    check!().with_type::<Sample>().for_each(|sample| {
        let defer = sample
            .defer_to
            .map(|n| format!(" {n} "))
            .unwrap_or_default();
        let pairs = [
            ("INPUT_NAME", sample.name.clone()),
            ("INPUT_DEFER-TO", defer),
            ("INPUT_MAX-RUNNERS", sample.max_runners.to_string()),
            ("INPUT_FORCE", sample.force.to_string().to_uppercase()),
            ("INPUT_OFFSET", sample.offset.to_string()),
        ];
        let pairs = pairs
            .into_iter()
            .map(|(n, v)| (VarName::from(n), VarValue::from(v)));
        let environment = Environment::from_pairs(pairs)?;
        assert_eq!(&environment.inputs.parse::<Sample>()?, sample);
        Ok::<(), CaseError>(())
    });
}

#[test]
fn an_input_that_does_not_parse_names_itself() {
    check!()
        .with_type::<(String, bool)>()
        .for_each(|(text, in_range)| {
            let value = if *in_range {
                "70000".to_owned()
            } else {
                text.clone()
            };
            let pairs =
                [("INPUT_MAX-RUNNERS", value), ("INPUT_NAME", String::new())];
            let set = |(n, v): (&str, String)| (n.into(), v.into());
            let pairs = pairs.into_iter().map(set);
            let inputs = Environment::from_pairs(pairs)?.inputs;
            let parsed = inputs.parse::<Sample>();
            let Err(InputError::Invalid(error)) = parsed else {
                return Err(CaseError::Input(InputError::NoCommand));
            };
            let named = matches!(
                &error,
                FieldError::At { input, .. } if input.as_ref() == "max-runners"
            );
            let missing = error.to_string().starts_with("missing field");
            assert!(named || missing, "{error}");
            Ok::<(), CaseError>(())
        });
}

#[test]
fn json_inputs_parse_whole_documents_and_refuse_others() {
    check!()
        .with_type::<(Vec<u8>, bool)>()
        .for_each(|(numbers, break_it)| {
            let json = serde_json::to_string(numbers)?;
            let text = if *break_it { format!("{json}]") } else { json };
            let pairs = [(InputName::from("list"), InputValue::from(text))];
            let inputs: Inputs = pairs.into_iter().collect();
            match inputs.parse::<Holder>() {
                Ok(holder) => assert!(
                    !break_it && holder.list == JsonInput(numbers.clone())
                ),
                Err(error) => {
                    assert!(*break_it && error.to_string().contains("parse"));
                }
            }
            Ok::<(), serde_json::Error>(())
        });
}

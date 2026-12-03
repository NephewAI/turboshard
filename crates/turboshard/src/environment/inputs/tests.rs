//! Properties of the inputs parsed from the environment.

mod modes;

use bolero::check;
use bolero_generator::TypeGenerator;
use serde::Deserialize;

use super::{ActionInputs, InputError, JsonInput};
use crate::tests::support::CaseError;

/// A command's inputs, as a command would declare them.
#[derive(Debug, Clone, PartialEq, Deserialize, TypeGenerator)]
#[serde(rename_all = "kebab-case")]
struct DeclaredInputs {
    /// A plain string, kept as it is.
    #[serde(default)]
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
struct JsonListInput {
    /// The list.
    list: JsonInput<Vec<u8>>,
}

#[test]
fn inputs_parse_back_from_their_variables_hyphens_and_all() {
    check!().with_type::<DeclaredInputs>().for_each(|sample| {
        let defer = sample.defer_to.map(|n| n.to_string()).unwrap_or_default();
        let pairs = [
            ("name", sample.name.clone()),
            ("defer-to", defer),
            ("max-runners", sample.max_runners.to_string()),
            ("force", sample.force.to_string()),
            ("offset", sample.offset.to_string()),
        ];
        let pairs = pairs.into_iter().map(|(n, v)| (String::from(n), v));
        let inputs: ActionInputs = pairs.collect();
        assert_eq!(&inputs.parse_into::<DeclaredInputs>()?, sample);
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
            let pairs = [("max-runners", value), ("name", String::new())];
            let set = |(n, v): (&str, String)| (n.into(), v);
            let pairs = pairs.into_iter().map(set);
            let inputs: ActionInputs = pairs.collect();
            let parsed = inputs.parse_into::<DeclaredInputs>();
            let Err(InputError::Invalid(error)) = parsed else {
                return Err(InputError::NoCommand.into());
            };
            let said = error.to_string().to_lowercase();
            let named = said.contains("max-runners");
            assert!(named || said.contains("missing field"), "{said}");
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
            let pairs = [(String::from("list"), text)];
            let inputs: ActionInputs = pairs.into_iter().collect();
            match inputs.parse_into::<JsonListInput>() {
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

#[test]
fn a_parse_failure_names_its_cause_once_in_the_report() {
    check!().with_type::<String>().for_each(|text| {
        let marker = format!("\u{1}{}\u{1}", text.replace('\u{1}', ""));
        let error = InputError::from(envy::Error::Custom(marker.clone()));
        let report = format!("{:#}", eyre::Report::new(error));
        assert_eq!(report.matches(&marker).count(), 1);
    });
}

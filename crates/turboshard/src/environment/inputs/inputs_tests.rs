//! Properties of the inputs parsed from the environment.

use bolero::check;
use bolero_generator::TypeGenerator;
use serde::Deserialize;

use super::{ActionInputs, JsonInput};
use crate::lib_tests::helpers::shared_mocks::CaseError;

/// A command's inputs, declared the way a real command declares them.
#[derive(Debug, Clone, PartialEq, Deserialize, TypeGenerator)]
#[serde(rename_all = "kebab-case")]
struct DeclaredInputs {
    /// A plain string, which parsing keeps as it is.
    #[serde(default)]
    name: String,
    /// A number that may be empty.
    defer_to: Option<u32>,
    /// A number whose input name has a hyphen.
    max_runners: u16,
    /// A boolean flag.
    force: bool,
    /// A signed number.
    offset: i32,
}

/// An input whose value is a JSON list.
#[derive(Deserialize)]
struct JsonListInput {
    /// The parsed list.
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

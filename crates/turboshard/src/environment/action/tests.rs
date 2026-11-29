//! Properties of the action's inputs, outputs and generated action.yml.

mod support;

use std::path::Path;
use turboshard_setups::InputName;

use bolero::check;
use serde_yaml_ng::Value;

use self::support::{ACTION_DIR, CaseError, Published};
use super::Action;
use crate::environment::Environment;
use crate::environment::vars::Vars;
use crate::tests::support::hosted;
use turboshard_setups::protocol::ActionOutput;

#[test]
fn every_declared_input_is_in_the_inputs_the_binary_reads_and_in_action_yml() {
    check!().with_type::<bool>().exhaustive().for_each(|_| {
        let published = Published::read()?;
        let names = published.names("inputs");
        let vars: Vars = Action::variable_names()
            .map(|name| (name, String::new()))
            .collect();
        let read = Action::read(&vars);
        for name in &names {
            assert!(read.get(&InputName::from(name.as_str())).is_some());
        }
        assert_eq!(
            format!("{read:?}").matches(',').count().saturating_add(1),
            names.len()
        );
        Ok::<(), CaseError>(())
    });
}

#[test]
fn every_output_is_declared_with_its_description() {
    check!()
        .with_type::<ActionOutput>()
        .exhaustive()
        .for_each(|output| {
            let published = Published::read()?;
            let name = output.output_name().to_string();
            let description = published.text("outputs", &name, "description");
            assert_eq!(
                description,
                Some(output.output_description().to_string())
            );
            Ok::<(), CaseError>(())
        });
}

#[test]
fn the_action_runs_the_launcher_on_node24_and_never_passes_every_input_as_json()
{
    check!().with_type::<bool>().exhaustive().for_each(|_| {
        let published = Published::read()?;
        let runs = published.0.get("runs");
        let using = runs.and_then(|runs| runs.get("using"));
        assert_eq!(using.and_then(Value::as_str), Some("node24"));
        let main = runs.and_then(|runs| runs.get("main"));
        assert_eq!(main.and_then(Value::as_str), Some("index.js"));
        assert!(Path::new(ACTION_DIR).join("index.js").is_file());
        assert!(runs.and_then(|runs| runs.get("steps")).is_none());
        let text =
            std::fs::read_to_string(Path::new(ACTION_DIR).join("action.yml"))?;
        assert!(!text.contains("toJSON(inputs)"));
        Ok::<(), CaseError>(())
    });
}

#[test]
fn an_action_prints_no_field_since_its_token_is_a_plain_string() {
    check!().with_type::<Action>().for_each(|action| {
        assert_eq!(format!("{action:?}"), "Action { .. }");
    });
}

#[test]
fn from_pairs_and_the_production_read_agree_on_every_input() {
    check!()
        .with_type::<Vec<Option<String>>>()
        .for_each(|values| {
            let names = Action::variable_names();
            let given: Vec<(String, String)> = names
                .zip(values)
                .filter_map(|(name, value)| Some((name, value.clone()?)))
                .collect();
            let vars: Vars = given.iter().cloned().collect();
            let from_pairs =
                Environment::from_pairs(hosted(given.clone()))?.inputs;
            assert_eq!(from_pairs, Action::read(&vars));
            for (name, value) in &given {
                let input = name.as_str().trim_start_matches("INPUT_");
                let read = from_pairs
                    .get(&InputName::from(input.to_lowercase()))
                    .map(ToString::to_string);
                assert_eq!(read, Some(value.clone()));
            }
            Ok::<(), crate::environment::EnvironmentError>(())
        });
}

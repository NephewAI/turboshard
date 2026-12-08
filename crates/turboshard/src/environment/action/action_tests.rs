//! Properties of the action's inputs, outputs and generated action.yml.

pub(crate) mod helpers;

use std::path::Path;
use turboshard_config::StepInput;

use bolero::check;
use serde_yaml_ng::Value;

use self::helpers::action_directory::{ACTION_DIR, PublishedAction};
use super::DeclaredAction;
use crate::environment::ProcessEnvironment;
use crate::environment::captured::CapturedVars;
use crate::lib_tests::helpers::shared_mocks::CaseError;
use crate::lib_tests::helpers::shared_mocks::hosted_step_variables;
use turboshard_setups::protocol::ActionOutput;

#[test]
fn every_declared_input_is_in_the_inputs_the_binary_reads_and_in_action_yml() {
    check!().with_type::<bool>().exhaustive().for_each(|_| {
        let published = PublishedAction::read_action_yml()?;
        let names = published.read_names_under("inputs");
        let vars: CapturedVars = DeclaredAction::variable_names()
            .map(|name| (name, String::new()))
            .collect();
        let read = DeclaredAction::read_from_vars(&vars);
        for name in &names {
            assert!(read.get_input(&StepInput::from(name.as_str())).is_some());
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
            let published = PublishedAction::read_action_yml()?;
            let name = output.output_name();
            let description =
                published.read_text_at("outputs", name, "description");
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
        let published = PublishedAction::read_action_yml()?;
        let runs = published.0.get("runs");
        let using = runs.and_then(|runs| runs.get("using"));
        assert_eq!(using.and_then(Value::as_str), Some("node24"));
        let main = runs.and_then(|runs| runs.get("main"));
        assert_eq!(main.and_then(Value::as_str), Some("index.ts"));
        assert!(Path::new(ACTION_DIR).join("index.ts").is_file());
        assert!(runs.and_then(|runs| runs.get("steps")).is_none());
        let text =
            std::fs::read_to_string(Path::new(ACTION_DIR).join("action.yml"))?;
        assert!(!text.contains("toJSON(inputs)"));
        Ok::<(), CaseError>(())
    });
}

#[test]
fn an_action_prints_no_field_since_its_token_is_a_plain_string() {
    check!().with_type::<DeclaredAction>().for_each(|action| {
        assert_eq!(format!("{action:?}"), "Action { .. }");
    });
}

#[test]
fn from_pairs_and_the_production_read_agree_on_every_input() {
    check!()
        .with_type::<Vec<Option<String>>>()
        .for_each(|values| {
            let names = DeclaredAction::variable_names();
            let given: Vec<(String, String)> = names
                .zip(values)
                .filter_map(|(name, value)| Some((name, value.clone()?)))
                .collect();
            let vars: CapturedVars = given.iter().cloned().collect();
            let from_pairs = ProcessEnvironment::from_pairs(
                hosted_step_variables(given.clone()),
            )?
            .inputs;
            assert_eq!(from_pairs, DeclaredAction::read_from_vars(&vars));
            for (name, value) in &given {
                let input = name.as_str().trim_start_matches("INPUT_");
                let read = from_pairs
                    .get_input(&StepInput::from(input.to_lowercase()))
                    .map(ToString::to_string);
                assert_eq!(read, Some(value.clone()));
            }
            Ok::<(), crate::environment::EnvironmentError>(())
        });
}

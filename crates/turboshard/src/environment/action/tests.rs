//! Properties of the action's inputs, outputs and generated action.yml.

mod support;

use std::path::Path;

use bolero::check;
use serde_yaml_ng::Value;

use self::support::{ACTION_DIR, CaseError, Published};
use super::Action;
use crate::actions::protocol::ActionOutput;
use crate::environment::InputName;

#[test]
fn every_declared_input_is_in_the_inputs_the_binary_reads_and_in_action_yml() {
    check!().with_type::<Action>().for_each(|action| {
        let published = Published::read()?;
        let names = published.names("inputs");
        let inputs = action.clone().into_inputs();
        for name in &names {
            assert!(inputs.get(&InputName::from(name.as_str())).is_some());
        }
        assert_eq!(
            format!("{inputs:?}").matches(',').count().saturating_add(1),
            names.len()
        );
        Ok::<(), CaseError>(())
    });
}

#[test]
fn every_output_is_declared_and_reads_the_step_that_runs_the_binary() {
    check!()
        .with_type::<ActionOutput>()
        .exhaustive()
        .for_each(|output| {
            let published = Published::read()?;
            let name = output.name().to_string();
            let description = published.text("outputs", &name, "description");
            assert_eq!(description, Some(output.description().to_string()));
            let value = published.text("outputs", &name, "value");
            assert_eq!(
                value,
                Some(format!("${{{{ steps.install-script.outputs.{name} }}}}"))
            );
            assert!(published.step("install-script").is_some());
            Ok::<(), CaseError>(())
        });
}

#[test]
fn the_run_step_is_the_committed_script_and_never_passes_every_input_as_json() {
    check!().with_type::<bool>().exhaustive().for_each(|_| {
        let published = Published::read()?;
        let step = published.step("install-script");
        let run = step.and_then(|step| step.get("run")?.as_str());
        let script =
            std::fs::read_to_string(Path::new(ACTION_DIR).join("install.sh"))?;
        assert_eq!(run, Some(script.as_str()));
        let text =
            std::fs::read_to_string(Path::new(ACTION_DIR).join("action.yml"))?;
        assert!(!text.contains("toJSON(inputs)"));
        Ok::<(), CaseError>(())
    });
}

#[test]
fn the_composite_step_gets_every_input_as_input_env() {
    check!().with_type::<bool>().exhaustive().for_each(|_| {
        let published = Published::read()?;
        let step = published.step("install-script");
        let env = step.and_then(|step| step.get("env")?.as_mapping());
        let names = published.names("inputs");
        assert_eq!(env.map(serde_yaml_ng::Mapping::len), Some(names.len()));
        for name in &names {
            let key = format!("INPUT_{}", name.to_uppercase());
            let value = env.and_then(|env| env.get(key.as_str()));
            let expected = format!("${{{{ inputs.{name} }}}}");
            assert_eq!(value.and_then(Value::as_str), Some(expected.as_str()));
        }
        let using = published.0.get("runs").and_then(|runs| runs.get("using"));
        assert_eq!(using.and_then(Value::as_str), Some("composite"));
        Ok::<(), CaseError>(())
    });
}

#[test]
fn an_action_prints_no_field_since_its_token_is_a_plain_string() {
    check!().with_type::<Action>().for_each(|action| {
        assert_eq!(format!("{action:?}"), "Action { .. }");
    });
}

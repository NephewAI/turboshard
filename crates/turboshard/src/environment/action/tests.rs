//! Properties of the action's declared inputs, outputs and generated action.yml.

use std::path::Path;

use bolero::check;
use serde_yaml_ng::Value;

use super::*;
use crate::actions::protocol::ActionOutput;

/// The action directory in the source tree.
const ACTION_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../action");

/// Why a property's setup went wrong.
#[derive(Debug, thiserror::Error)]
enum CaseError {
    /// A file couldn't be read.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// The YAML didn't parse.
    #[error(transparent)]
    Yaml(#[from] serde_yaml_ng::Error),
}

/// The generated action.yml.
struct Published(Value);

impl Published {
    /// Parses the generated file.
    fn read() -> Result<Self, CaseError> {
        let text =
            std::fs::read_to_string(Path::new(ACTION_DIR).join("action.yml"))?;
        Ok(Self(serde_yaml_ng::from_str(&text)?))
    }

    /// The text at `section.name.field`.
    fn text(&self, section: &str, name: &str, field: &str) -> Option<String> {
        let found = self.0.get(section)?.get(name)?.get(field)?;
        found.as_str().map(str::to_owned)
    }

    /// The names under `section`.
    fn names(&self, section: &str) -> Vec<String> {
        let mapping = self.0.get(section).and_then(Value::as_mapping);
        let keys = mapping.into_iter().flat_map(|m| m.keys());
        keys.filter_map(Value::as_str).map(str::to_owned).collect()
    }

    /// The step with this id.
    fn step(&self, id: &str) -> Option<&Value> {
        let steps = self.0.get("runs")?.get("steps")?.as_sequence()?;
        steps
            .iter()
            .find(|step| step.get("id").and_then(Value::as_str) == Some(id))
    }
}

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
fn the_run_step_is_the_committed_script_and_gets_every_input_as_input_env() {
    check!().with_type::<bool>().exhaustive().for_each(|_| {
        let published = Published::read()?;
        let step = published.step("install-script");
        let run = step.and_then(|step| step.get("run")?.as_str());
        let script =
            std::fs::read_to_string(Path::new(ACTION_DIR).join("install.sh"))?;
        assert_eq!(run, Some(script.as_str()));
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
        let text =
            std::fs::read_to_string(Path::new(ACTION_DIR).join("action.yml"))?;
        assert!(!text.contains("toJSON(inputs)"));
        Ok::<(), CaseError>(())
    });
}

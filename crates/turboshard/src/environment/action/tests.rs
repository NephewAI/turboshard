//! Properties of the action's declared inputs, outputs and generated action.yml.

use std::path::Path;
use std::process::Command;

use bolero::check;
use serde_yaml_ng::Value;

use super::*;
use crate::actions::protocol::ActionOutput;

/// The action directory in the source tree.
const ACTION_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../action");

/// Why a property's setup went wrong.
#[derive(Debug, thiserror::Error)]
enum CaseError {
    /// A file or process failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// The YAML didn't parse.
    #[error(transparent)]
    Yaml(#[from] serde_yaml_ng::Error),
    /// The script that wires outputs failed.
    #[error("wire.sh failed")]
    Wire,
}

/// The generated action.yml as the release publishes it: wired by wire.sh.
struct Published(Value);

impl Published {
    /// Copies the generated file, runs wire.sh on the copy and parses it.
    fn read() -> Result<Self, CaseError> {
        let directory = tempfile::tempdir()?;
        let copy = directory.path().join("action.yml");
        std::fs::copy(Path::new(ACTION_DIR).join("action.yml"), &copy)?;
        let wire = Path::new(ACTION_DIR).join("wire.sh");
        let status = Command::new("bash").arg(wire).arg(&copy).status()?;
        if !status.success() {
            return Err(CaseError::Wire);
        }
        Ok(Self(serde_yaml_ng::from_str(&std::fs::read_to_string(
            copy,
        )?)?))
    }

    /// The text at `section.name.field`.
    fn text(&self, section: &str, name: &str, field: &str) -> Option<String> {
        let found = self.0.get(section)?.get(name)?.get(field)?;
        found.as_str().map(str::to_owned)
    }
}

#[test]
fn every_declared_input_is_in_the_inputs_the_binary_reads_and_in_action_yml() {
    check!().with_type::<Action>().for_each(|action| {
        let published = Published::read()?;
        let declared = published.0.get("inputs").and_then(Value::as_mapping);
        let names: Vec<&str> = declared
            .iter()
            .flat_map(|m| m.keys())
            .filter_map(Value::as_str)
            .collect();
        let inputs = action.clone().into_inputs();
        for name in &names {
            assert!(inputs.get(&InputName::from(*name)).is_some(), "{name}");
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
            Ok::<(), CaseError>(())
        });
}

#[test]
fn the_script_step_is_the_committed_script_and_gets_every_input_as_json() {
    check!().with_type::<bool>().exhaustive().for_each(|_| {
        let published = Published::read()?;
        let steps = published.0.get("runs").and_then(|runs| runs.get("steps"));
        let step = steps
            .and_then(Value::as_sequence)
            .and_then(|steps| steps.first());
        let run = step
            .and_then(|step| step.get("run"))
            .and_then(Value::as_str);
        let script =
            std::fs::read_to_string(Path::new(ACTION_DIR).join("install.sh"))?;
        assert_eq!(run, Some(script.as_str()));
        assert!(script.contains("${{ toJSON(inputs) }}"));
        let using = published.0.get("runs").and_then(|runs| runs.get("using"));
        assert_eq!(using.and_then(Value::as_str), Some("composite"));
        Ok::<(), CaseError>(())
    });
}

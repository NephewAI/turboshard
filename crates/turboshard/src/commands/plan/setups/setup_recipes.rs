//! Each capability's setup, as the runner takes it.

use std::collections::BTreeSet;

use github_actions_models::workflow::job::Step as JobStep;
use serde_json::{Map, Value};
use turboshard_plan::CapName;

use turboshard_config::{
    CapabilityDefinition, CapabilitySource, SetupStep as ConfigStep,
};
use turboshard_setups::{CheckError, InvalidSetupError, SetupRecipe};

/// One capability's setup; none for a host trait.
pub(super) fn build_setup_recipe(
    name: &CapName,
    capability: &CapabilityDefinition,
) -> Result<Option<SetupRecipe>, CheckError> {
    match &capability.kind {
        CapabilitySource::Host(_) => Ok(None),
        CapabilitySource::Steps(steps) => {
            let (post, after) = (&capability.post, &capability.after);
            let read = |list: &[ConfigStep]| {
                list.iter()
                    .map(|step| {
                        read_job_step(step).map_err(|error| format!("{error}"))
                    })
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|reason| refuse_setup_as_written(name, &reason))
            };
            Ok(Some(SetupRecipe {
                capability: name.clone(),
                steps: read(steps)?,
                post: read(post)?,
                after: after.iter().cloned().collect::<BTreeSet<_>>(),
            }))
        }
    }
}

/// A config step as a workflow's job holds it.
fn read_job_step(step: &ConfigStep) -> Result<JobStep, serde_json::Error> {
    let mut value = serde_json::to_value(step)?;
    value
        .as_object_mut()
        .into_iter()
        .for_each(spell_as_job_fields);
    serde_json::from_value(value)
}

/// A config step's fields, as a job's step spells them.
fn spell_as_job_fields(map: &mut Map<String, Value>) {
    let local = map
        .get("uses")
        .and_then(Value::as_str)
        .and_then(|uses| uses.strip_prefix("$/"))
        .map(|path| Value::String(format!("./{path}")));
    if let Some(local) = local {
        map.insert("uses".to_owned(), local);
    }
    for key in ["continue-on-error", "timeout-minutes"] {
        let text = map.get(key).and_then(Value::as_str);
        if let Some(spelled) = text.map(read_scalar_value) {
            map.insert(key.to_owned(), spelled);
        }
    }
}

/// Text as the boolean or number it spells, else as the text it is.
fn read_scalar_value(text: &str) -> Value {
    text.parse::<bool>()
        .map(Value::from)
        .or_else(|_| text.parse::<u64>().map(Value::from))
        .unwrap_or_else(|_| Value::from(text))
}

/// A setup the runner can't take as written.
fn refuse_setup_as_written(name: &CapName, reason: &str) -> CheckError {
    CheckError {
        capability: name.clone(),
        step: None,
        problem: InvalidSetupError::Unsupported {
            reason: reason.to_owned(),
        },
    }
}

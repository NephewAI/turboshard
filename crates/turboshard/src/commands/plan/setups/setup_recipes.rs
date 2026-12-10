//! The conversion of one capability's config steps into the job steps the
//! runner executes.

use std::collections::BTreeSet;

use github_actions_models::workflow::job::Step as JobStep;
use serde_json::{Map, Value};
use turboshard_plan::CapName;

use turboshard_config::{CapabilityDefinition, SetupStep as ConfigStep};
use turboshard_setups::{CheckError, InvalidSetupError, SetupRecipe};

/// Builds the setup of one capability, or `None` for a host trait that needs no
/// setup.
pub(super) fn build_setup_recipe(
    name: &CapName,
    capability: &CapabilityDefinition,
) -> Result<Option<SetupRecipe>, CheckError> {
    match capability {
        CapabilityDefinition::Host { .. } => Ok(None),
        CapabilityDefinition::Steps {
            steps, post, after, ..
        } => {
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

/// Converts a config step into a workflow job step.
fn read_job_step(step: &ConfigStep) -> Result<JobStep, serde_json::Error> {
    let mut value = serde_json::to_value(step)?;
    value
        .as_object_mut()
        .into_iter()
        .for_each(spell_as_job_fields);
    serde_json::from_value(value)
}

/// Rewrites a config step's fields to the spelling of a job step: `$/` paths
/// become `./` and scalar strings become typed values.
fn spell_as_job_fields(map: &mut Map<String, Value>) {
    let local = map
        .get("uses")
        .and_then(Value::as_str)
        .and_then(|uses| uses.strip_prefix("$/"))
        .map(|path| Value::String(format!("./{path}")));
    if let Some(local) = local {
        map.insert("uses".to_owned(), local);
    }
    map.get_mut("parallel")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object_mut)
        .for_each(spell_as_job_fields);
    for key in ["continue-on-error", "timeout-minutes", "background"] {
        let text = map.get(key).and_then(Value::as_str);
        if let Some(spelled) = text.map(read_scalar_value) {
            map.insert(key.to_owned(), spelled);
        }
    }
}

/// Reads text as the boolean or number it spells, or keeps it as text.
fn read_scalar_value(text: &str) -> Value {
    text.parse::<bool>()
        .map(Value::from)
        .or_else(|_| text.parse::<u64>().map(Value::from))
        .unwrap_or_else(|_| Value::from(text))
}

/// Builds the error for a setup that the runner cannot take as written.
fn refuse_setup_as_written(name: &CapName, reason: &str) -> CheckError {
    CheckError {
        capability: name.clone(),
        step: None,
        problem: InvalidSetupError::Unsupported {
            reason: reason.to_owned(),
        },
    }
}

#[cfg(test)]
mod setup_recipes_tests;

//! Each capability's setup, as the runner takes it.

use std::collections::{BTreeMap, BTreeSet};

use github_actions_models::workflow::job::Step as JobStep;
use serde_json::{Map, Value};
use turboshard_plan::CapName;

use turboshard_config::{
    CapabilityDefinition, CapabilitySetup as ConfigSetup,
    SetupStep as ConfigStep,
};
use turboshard_setups::InputName;
use turboshard_setups::{
    ActionUse, CheckError, InvalidSetupError, SetupBody, SetupRecipe,
};

/// One capability's setup; none for a host trait.
pub(super) fn build_setup_recipe(
    name: &CapName,
    capability: &CapabilityDefinition,
) -> Result<Option<SetupRecipe>, CheckError> {
    let (body, after) = match capability {
        CapabilityDefinition::Host => return Ok(None),
        CapabilityDefinition::Action { setup, after, .. } => {
            (Ok(read_action_setup(setup)), after)
        }
        CapabilityDefinition::Steps {
            steps, post, after, ..
        } => (read_job_steps(steps, post), after),
    };
    let body = body.map_err(|reason| refuse_setup_as_written(name, &reason))?;
    Ok(Some(SetupRecipe {
        capability: name.clone(),
        body,
        after: after.iter().cloned().collect::<BTreeSet<_>>(),
    }))
}

/// The action a setup runs, with its inputs and environment.
fn read_action_setup(setup: &ConfigSetup) -> SetupBody {
    let none = (BTreeMap::new(), BTreeMap::new());
    let (uses, (with, env)) = match setup {
        ConfigSetup::Bare(uses) => (uses, none),
        ConfigSetup::WithInputs(map) => {
            (&map.uses, (map.with.clone(), map.env.clone()))
        }
    };
    let with = with
        .into_iter()
        .map(|(name, text)| (InputName::from(name.0), text.0))
        .collect();
    let env = env.into_iter().map(|(name, text)| (name, text.0)).collect();
    SetupBody::Action(ActionUse {
        uses: uses.clone(),
        with,
        env,
    })
}

/// The workflow steps a setup runs, and its post steps.
fn read_job_steps(
    steps: &[ConfigStep],
    post: &[ConfigStep],
) -> Result<SetupBody, String> {
    let read = |list: &[ConfigStep]| {
        list.iter()
            .map(|step| read_job_step(step).map_err(|error| format!("{error}")))
            .collect::<Result<Vec<_>, _>>()
    };
    Ok(SetupBody::Steps {
        steps: read(steps)?,
        post: read(post)?,
    })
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

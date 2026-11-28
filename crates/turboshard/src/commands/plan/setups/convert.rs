//! Each capability's setup, as the runner takes it.

use std::collections::{BTreeMap, BTreeSet};

use github_actions_models::workflow::job::Step as JobStep;
use serde_json::{Map, Value};
use turboshard_plan::CapName;

use super::Recipes;
use crate::actions::setups::{
    ActionUse, CheckError, Problem, Setup, SetupBody,
};
use crate::config::{Capability, Setup as ConfigSetup, Step as ConfigStep};
use crate::environment::{InputName, InputValue, Reason};
use crate::readiness::EnvValue;

impl Recipes<'_> {
    /// One capability's setup; none for a host trait.
    pub(super) fn setup(
        name: &CapName,
        capability: &Capability,
    ) -> Result<Option<Setup>, CheckError> {
        let (body, after) = match capability {
            Capability::Host => return Ok(None),
            Capability::Action { setup, after, .. } => {
                (Self::action(setup), after)
            }
            Capability::Steps { steps, after, .. } => {
                (Self::steps(steps), after)
            }
        };
        let body = body.map_err(|reason| Self::refused(name, &reason))?;
        Ok(Some(Setup {
            capability: name.clone(),
            body,
            after: after.iter().cloned().collect::<BTreeSet<_>>(),
        }))
    }

    /// The action a setup runs, with its inputs and environment.
    fn action(setup: &ConfigSetup) -> Result<SetupBody, Reason> {
        let none = (BTreeMap::new(), BTreeMap::new());
        let (uses, (with, env)) = match setup {
            ConfigSetup::Action(uses) => (uses, none),
            ConfigSetup::Uses(map) => {
                (&map.uses, (map.with.clone(), map.env.clone()))
            }
        };
        let uses = uses
            .to_string()
            .parse()
            .map_err(|error| Reason::from(format!("{error}")))?;
        let with = with
            .into_iter()
            .map(|(name, text)| {
                (InputName::from(name.as_ref()), InputValue::from(text.0))
            })
            .collect();
        let env = env
            .into_iter()
            .map(|(name, text)| (name, EnvValue::from(text.0)))
            .collect();
        Ok(SetupBody::Action(ActionUse { uses, with, env }))
    }

    /// The workflow steps a setup runs.
    fn steps(steps: &[ConfigStep]) -> Result<SetupBody, Reason> {
        let read = |step: &ConfigStep| {
            Self::job_step(step)
                .map_err(|error| Reason::from(format!("{error}")))
        };
        steps
            .iter()
            .map(read)
            .collect::<Result<_, _>>()
            .map(SetupBody::Steps)
    }

    /// A config step as a workflow's job holds it.
    fn job_step(step: &ConfigStep) -> Result<JobStep, serde_json::Error> {
        let mut value = serde_json::to_value(step)?;
        value.as_object_mut().into_iter().for_each(Self::as_job);
        serde_json::from_value(value)
    }

    /// A config step's fields, as a job's step spells them.
    fn as_job(map: &mut Map<String, Value>) {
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
            if let Some(spelled) = text.map(Self::scalar) {
                map.insert(key.to_owned(), spelled);
            }
        }
    }

    /// Text as the boolean or number it spells, else as the text it is.
    fn scalar(text: &str) -> Value {
        text.parse::<bool>()
            .map(Value::from)
            .or_else(|_| text.parse::<u64>().map(Value::from))
            .unwrap_or_else(|_| Value::from(text))
    }

    /// A setup the runner can't take as written.
    fn refused(name: &CapName, reason: &Reason) -> CheckError {
        CheckError {
            capability: name.clone(),
            step: None,
            problem: Problem::Unsupported {
                reason: reason.clone(),
            },
        }
    }
}

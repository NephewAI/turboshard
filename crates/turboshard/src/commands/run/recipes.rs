//! The config's capabilities, as the setups runner reads them.

use std::collections::{BTreeMap, BTreeSet};

use github_actions_models::workflow::job::Step as JobStep;
use serde_json::Value;
use turboshard_plan::{CapName, EnvVar};

use super::RunError;
use crate::actions::protocol::Message;
use crate::actions::setups as runner;
use crate::config::{Capability, Setup, Step};
use crate::environment::{InputName, InputValue, Reason};
use crate::readiness::EnvValue;

/// The config's capabilities, ready to become the runner's setups.
#[derive(Debug, Clone, Copy)]
pub struct Recipes<'a>(pub &'a BTreeMap<CapName, Capability>);

impl Recipes<'_> {
    /// One setup per capability that has one; a host trait has none.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::collections::BTreeMap;
    /// use turboshard::commands::Recipes;
    /// use turboshard::config::Capability;
    ///
    /// let mut capabilities = BTreeMap::new();
    /// capabilities.insert("linux".into(), Capability::Host);
    /// assert!(Recipes(&capabilities).setups().unwrap().is_empty());
    /// ```
    pub fn setups(&self) -> Result<Vec<runner::Setup>, RunError> {
        let mut setups = Vec::new();
        for (name, capability) in self.0 {
            let made = Self::setup(name, capability).map_err(|reason| {
                RunError::Recipe {
                    capability: Message::from(name.to_string()),
                    reason,
                }
            })?;
            setups.extend(made);
        }
        Ok(setups)
    }

    /// The setup a capability makes, or why it can't.
    fn setup(
        name: &CapName,
        capability: &Capability,
    ) -> Result<Option<runner::Setup>, Reason> {
        let (body, after) = match capability {
            Capability::Host => return Ok(None),
            Capability::Action { setup, after, .. } => {
                (runner::SetupBody::Action(Self::action(setup)?), after)
            }
            Capability::Steps { steps, after, .. } => {
                (runner::SetupBody::Steps(Self::steps(steps)?), after)
            }
        };
        Ok(Some(runner::Setup {
            capability: name.clone(),
            body,
            after: after.iter().cloned().collect::<BTreeSet<_>>(),
        }))
    }

    /// An action as the runner runs it.
    fn action(setup: &Setup) -> Result<runner::ActionUse, Reason> {
        let (uses, with, env) = match setup {
            Setup::Action(uses) => (uses, BTreeMap::new(), BTreeMap::new()),
            Setup::Uses(used) => {
                let with = used
                    .with
                    .iter()
                    .map(|(k, v)| (InputName::from(k.to_string()), v.0.clone()))
                    .map(|(k, v)| (k, InputValue::from(v)))
                    .collect();
                let env = used
                    .env
                    .iter()
                    .map(|(k, v)| (k.clone(), EnvValue::from(v.0.clone())))
                    .collect::<BTreeMap<EnvVar, EnvValue>>();
                (&used.uses, with, env)
            }
        };
        let uses = uses.to_string().parse().map_err(
            |error: runner::ActionRefError| Reason::from(error.to_string()),
        )?;
        Ok(runner::ActionUse { uses, with, env })
    }

    /// Workflow steps as a job holds them.
    fn steps(steps: &[Step]) -> Result<Vec<JobStep>, Reason> {
        steps.iter().map(Self::step).collect()
    }

    /// One step, through the JSON a workflow would write.
    fn step(step: &Step) -> Result<JobStep, Reason> {
        let wrong = |error: serde_json::Error| Reason::from(error.to_string());
        let mut json = serde_json::to_value(step).map_err(wrong)?;
        if let Value::Object(fields) = &mut json {
            Self::workflow_spelling(fields);
        }
        serde_json::from_value(json).map_err(wrong)
    }

    /// The config's `$/dir` and text flags, in the workflow's spelling.
    fn workflow_spelling(fields: &mut serde_json::Map<String, Value>) {
        let local = fields
            .get("uses")
            .and_then(Value::as_str)
            .and_then(|uses| uses.strip_prefix("$/"))
            .map(|path| format!("./{path}"));
        if let Some(local) = local {
            fields.insert("uses".to_owned(), Value::String(local));
        }
        for name in ["continue-on-error", "timeout-minutes"] {
            let parsed = fields
                .get(name)
                .and_then(Value::as_str)
                .and_then(|text| serde_json::from_str::<Value>(text).ok())
                .filter(|value| value.is_boolean() || value.is_number());
            if let Some(parsed) = parsed {
                fields.insert(name.to_owned(), parsed);
            }
        }
    }
}

#[cfg(test)]
mod tests;

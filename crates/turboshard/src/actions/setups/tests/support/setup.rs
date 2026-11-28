//! Building setups for the scenarios.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use github_actions_models::workflow::job::Step;
use turboshard_plan::{CapName, EnvVar};

use crate::actions::setups::{ActionUse, Setup, SetupBody};
use crate::environment::{InputName, InputValue};
use crate::readiness::EnvValue;

impl Setup {
    /// A setup running a local action with inputs.
    pub(in super::super) fn action(
        name: &str,
        path: &str,
        with: &[(&str, &str)],
    ) -> io::Result<Self> {
        Self::remote(name, &format!("$/{path}"), with)
    }

    /// A setup running an action written as in the config, with inputs.
    pub(in super::super) fn remote(
        name: &str,
        text: &str,
        with: &[(&str, &str)],
    ) -> io::Result<Self> {
        let used = ActionUse {
            uses: text.parse().map_err(io::Error::other)?,
            with: with
                .iter()
                .map(|(k, v)| (InputName::from(*k), InputValue::from(*v)))
                .collect(),
            env: BTreeMap::<EnvVar, EnvValue>::new(),
        };
        Ok(Self {
            capability: CapName::from(name),
            body: SetupBody::Action(used),
            after: BTreeSet::new(),
        })
    }

    /// A setup of workflow steps written as YAML.
    pub(in super::super) fn steps(name: &str, yaml: &str) -> Self {
        let steps: Vec<Step> =
            serde_yaml_ng::from_str(yaml).unwrap_or_default();
        Self {
            capability: CapName::from(name),
            body: SetupBody::Steps(steps),
            after: BTreeSet::new(),
        }
    }

    /// The same setup, started after others.
    pub(in super::super) fn after(mut self, others: &[&str]) -> Self {
        self.after = others.iter().map(|o| CapName::from(*o)).collect();
        self
    }
}

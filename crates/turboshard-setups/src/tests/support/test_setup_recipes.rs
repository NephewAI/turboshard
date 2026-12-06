//! Building setups for the scenarios.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use turboshard_config::StepInput;

use github_actions_models::workflow::job::Step;
use turboshard_plan::{CapName, EnvVar};

use crate::{ActionUse, SetupBody, SetupRecipe};

impl SetupRecipe {
    /// A setup running a local action with inputs.
    pub(in super::super) fn from_local_action(
        name: &str,
        path: &str,
        with: &[(&str, &str)],
    ) -> io::Result<Self> {
        Self::from_remote_action(name, &format!("$/{path}"), with)
    }

    /// A setup running an action written as in the config, with inputs.
    pub(in super::super) fn from_remote_action(
        name: &str,
        text: &str,
        with: &[(&str, &str)],
    ) -> io::Result<Self> {
        let used = ActionUse {
            uses: text.parse().map_err(io::Error::other)?,
            with: with
                .iter()
                .map(|(k, v)| (StepInput::from(*k), String::from(*v)))
                .collect(),
            env: BTreeMap::<EnvVar, String>::new(),
        };
        Ok(Self {
            capability: CapName::from(name),
            body: SetupBody::Action(used),
            after: BTreeSet::new(),
        })
    }

    /// A setup of workflow steps written as YAML.
    pub(in super::super) fn from_steps_yaml(name: &str, yaml: &str) -> Self {
        let steps: Vec<Step> =
            serde_yaml_ng::from_str(yaml).unwrap_or_default();
        Self {
            capability: CapName::from(name),
            body: SetupBody::Steps {
                steps,
                post: Vec::new(),
            },
            after: BTreeSet::new(),
        }
    }

    /// The same setup, with inline post steps written as YAML.
    pub(in super::super) fn with_post_yaml(mut self, yaml: &str) -> Self {
        let post: Vec<Step> = serde_yaml_ng::from_str(yaml).unwrap_or_default();
        if let SetupBody::Steps { post: written, .. } = &mut self.body {
            *written = post;
        }
        self
    }

    /// The same setup, started after others.
    pub(in super::super) fn with_waits_after(
        mut self,
        others: &[&str],
    ) -> Self {
        self.after = others.iter().map(|o| CapName::from(*o)).collect();
        self
    }
}

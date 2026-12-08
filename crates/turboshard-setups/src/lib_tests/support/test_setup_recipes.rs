//! This module builds the setups for the test scenarios.

use std::collections::BTreeSet;
use std::io;

use github_actions_models::workflow::job::Step;
use turboshard_plan::CapName;

use crate::SetupRecipe;

impl SetupRecipe {
    /// Builds a setup that runs a local action with inputs.
    pub(in super::super) fn from_local_action(
        name: &str,
        path: &str,
        with: &[(&str, &str)],
    ) -> io::Result<Self> {
        Self::from_remote_action(name, &format!("$/{path}"), with)
    }

    /// Builds a setup that runs an action written as in the config, with
    /// inputs.
    pub(in super::super) fn from_remote_action(
        name: &str,
        text: &str,
        with: &[(&str, &str)],
    ) -> io::Result<Self> {
        let uses = text.replacen("$/", "./", 1);
        let inputs: serde_json::Map<String, serde_json::Value> = with
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).into()))
            .collect();
        let step =
            serde_json::json!({ "id": name, "uses": uses, "with": inputs });
        let step: Step =
            serde_json::from_value(step).map_err(io::Error::other)?;
        let steps = vec![step];
        Ok(Self {
            capability: CapName::from(name),
            steps,
            post: Vec::new(),
            after: BTreeSet::new(),
        })
    }

    /// Builds a setup of workflow steps written as YAML.
    pub(in super::super) fn from_steps_yaml(name: &str, yaml: &str) -> Self {
        let steps: Vec<Step> =
            serde_yaml_ng::from_str(yaml).unwrap_or_default();
        Self {
            capability: CapName::from(name),
            steps,
            post: Vec::new(),
            after: BTreeSet::new(),
        }
    }

    /// Returns the same setup with inline post steps written as YAML.
    pub(in super::super) fn with_post_yaml(mut self, yaml: &str) -> Self {
        self.post = serde_yaml_ng::from_str(yaml).unwrap_or_default();
        self
    }

    /// Returns the same setup, started after others.
    pub(in super::super) fn with_waits_after(
        mut self,
        others: &[&str],
    ) -> Self {
        self.after = others.iter().map(|o| CapName::from(*o)).collect();
        self
    }
}

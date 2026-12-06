//! Building setups for the scenarios.

use std::collections::BTreeSet;
use std::io;

use github_actions_models::workflow::job::Step;
use turboshard_plan::CapName;

use crate::SetupRecipe;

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
        let uses = text.replacen("$/", "./", 1);
        let inputs: String = with
            .iter()
            .map(|(key, value)| format!("    {key}: {value:?}\n"))
            .collect();
        let with = if inputs.is_empty() {
            String::new()
        } else {
            format!("  with:\n{inputs}")
        };
        let step = format!("- id: {name}\n  uses: {uses}\n{with}");
        let steps: Vec<Step> =
            serde_yaml_ng::from_str(&step).map_err(io::Error::other)?;
        Ok(Self {
            capability: CapName::from(name),
            steps,
            post: Vec::new(),
            after: BTreeSet::new(),
        })
    }

    /// A setup of workflow steps written as YAML.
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

    /// The same setup, with inline post steps written as YAML.
    pub(in super::super) fn with_post_yaml(mut self, yaml: &str) -> Self {
        self.post = serde_yaml_ng::from_str(yaml).unwrap_or_default();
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

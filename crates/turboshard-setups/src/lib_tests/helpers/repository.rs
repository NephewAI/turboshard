//! The scratch repository that setups run in, and the runs built on it.

pub(crate) mod scene_builder;
pub(crate) mod test_repo;

use github_actions_models::workflow::job::Step;
pub(crate) use scene_builder::SceneBuilder;
use std::collections::BTreeSet;
use std::io::{self, Write};
use std::sync::{Arc, Mutex, PoisonError};
pub(crate) use test_repo::TestRepo;
use turboshard_plan::CapName;

use crate::{SetupExports, SetupRecipe};

/// Builds a set of capability names from strings.
pub(crate) fn pick_caps(names: &[&str]) -> BTreeSet<CapName> {
    names.iter().map(|n| CapName::from(*n)).collect()
}

/// Returns the value that an export set has for a variable.
pub(crate) fn pick_env_of(
    exports: &SetupExports,
    name: &str,
) -> Option<String> {
    let found = exports.env.iter().find(|(k, _)| k.0 == name);
    found.map(|(_, v)| v.clone())
}

/// A writer whose clones share one buffer, which holds what setups print.
#[derive(Debug, Clone, Default)]
pub(crate) struct OutputCapture(Arc<Mutex<Vec<u8>>>);

impl OutputCapture {
    /// Returns everything written so far, as text.
    pub(crate) fn read_contents(&self) -> String {
        let buffer = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&buffer).into_owned()
    }
}

impl Write for OutputCapture {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut buffer = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        buffer.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl SetupRecipe {
    /// Builds a setup that runs a local action with inputs.
    pub(crate) fn from_local_action(
        name: &str,
        path: &str,
        with: &[(&str, &str)],
    ) -> io::Result<Self> {
        Self::from_remote_action(name, &format!("$/{path}"), with)
    }

    /// Builds a setup that runs an action written as in the config, with
    /// inputs.
    pub(crate) fn from_remote_action(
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
    pub(crate) fn from_steps_yaml(name: &str, yaml: &str) -> Self {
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
    pub(crate) fn with_post_yaml(mut self, yaml: &str) -> Self {
        self.post = serde_yaml_ng::from_str(yaml).unwrap_or_default();
        self
    }

    /// Returns the same setup, started after others.
    pub(crate) fn with_waits_after(mut self, others: &[&str]) -> Self {
        self.after = others.iter().map(|o| CapName::from(*o)).collect();
        self
    }
}

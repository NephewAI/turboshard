//! Extra environment for the tasks that ask for it.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{EnvVar, ShardTemplate, TaskKey};

/// Task ids an overlay skips: listed, or a template that renders to a list.
#[derive(
    Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TypeGenerator,
)]
#[serde(untagged)]
pub enum OverlayExcept {
    /// Task ids.
    Ids(#[generator(produce::<Vec<_>>().with().len(0usize..=2))] Vec<TaskKey>),
    /// Space-separated task ids, filled from the `vars` input.
    Template(ShardTemplate),
}

/// Extra environment for the tasks that ask for it.
#[derive(
    Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct TaskOverlay {
    /// Applies when this renders to other than empty or `false`; else always.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<ShardTemplate>,
    /// Task ids the overlay skips.
    #[serde(default)]
    pub except: OverlayExcept,
    /// Variables it sets; each must be in the task's `passThroughEnv`.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub set: BTreeMap<EnvVar, ShardTemplate>,
}

impl Default for OverlayExcept {
    fn default() -> Self {
        Self::Ids(Vec::new())
    }
}

impl TaskOverlay {
    /// Every template the overlay holds.
    pub fn shard_templates(&self) -> impl Iterator<Item = &ShardTemplate> {
        let except = match &self.except {
            OverlayExcept::Template(template) => Some(template),
            OverlayExcept::Ids(_) => None,
        };
        self.when.iter().chain(except).chain(self.set.values())
    }
}

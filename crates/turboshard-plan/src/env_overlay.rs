//! Overlays: extra environment for tasks tagged `env:<name>`.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{EnvVar, OverlayName};
use crate::shard_template::ShardTemplate;
use crate::task::TaskKey;

/// Extra environment for the tasks that ask for it.
///
/// # Examples
///
/// ```
/// use turboshard_plan::EnvOverlay;
///
/// let overlay: EnvOverlay = serde_json::from_str(
///     r#"{"when": "{changed_since}", "set": {"SINCE": "{changed_since}"}}"#,
/// ).unwrap();
/// assert_eq!(overlay.set.len(), 1);
/// ```
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct EnvOverlay {
    /// Applies when this renders to more than empty or `false`; else always.
    #[serde(default)]
    pub when: Option<ShardTemplate>,
    /// Task ids the overlay skips.
    #[serde(default)]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub except: Vec<TaskKey>,
    /// Variables it sets; each must be in the task's `passThroughEnv`.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub set: BTreeMap<EnvVar, ShardTemplate>,
}

/// The config's overlays, by name.
pub type OverlayMap = BTreeMap<OverlayName, EnvOverlay>;

/// Environment set for every task in a shard, as templates.
pub type EnvTemplates = BTreeMap<EnvVar, ShardTemplate>;

#[cfg(test)]
mod tests;

//! Overlays: extra environment for tasks tagged `env:<name>`.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{EnvVar, OverlayName};
use crate::task::TaskKey;
use crate::template::Template;

/// Extra environment for the tasks that ask for it.
///
/// # Examples
///
/// ```
/// use turboshard_plan::Overlay;
///
/// let overlay: Overlay = serde_json::from_str(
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
pub struct Overlay {
    /// Applies when this renders to something other than empty or `false`; always when absent.
    #[serde(default)]
    pub when: Option<Template>,
    /// Task ids the overlay skips.
    #[serde(default)]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub except: Vec<TaskKey>,
    /// Variables it sets; each must be in the task's `passThroughEnv`.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub set: BTreeMap<EnvVar, Template>,
}

/// The config's overlays, by name.
pub type Overlays = BTreeMap<OverlayName, Overlay>;

/// Environment set for every task in a shard, as templates.
pub type EnvTemplates = BTreeMap<EnvVar, Template>;

#[cfg(test)]
mod tests;

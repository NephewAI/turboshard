//! The environment overlay type and the maps that hold overlays and environment
//! templates.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{EnvVar, OverlayName};
use crate::shards::template::ShardTemplate;
use crate::tasks::input::TaskKey;

/// # Environment Overlay
///
/// Extra environment variables for tasks that carry a matching `env:<name>`
/// tag. A task can only receive a variable that it lists in its
/// `passThroughEnv` in `turbo.json`.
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
    /// A template that decides whether the overlay applies. It applies when the
    /// template renders to something other than empty or `false`, and always
    /// applies when `None`.
    #[serde(default)]
    pub when: Option<ShardTemplate>,
    /// Task ids that the overlay skips. Empty means that it skips none.
    #[serde(default)]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub except: Vec<TaskKey>,
    /// The variables the overlay sets, each as a template that renders to the
    /// value.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub set: BTreeMap<EnvVar, ShardTemplate>,
}

/// # Overlay Map
///
/// The config's overlays, keyed by the name a task's `env:` tag uses.
pub type OverlayMap = BTreeMap<OverlayName, EnvOverlay>;

/// # Environment Templates
///
/// Environment variables that every task in a shard receives, as templates
/// keyed by variable name.
pub type EnvTemplates = BTreeMap<EnvVar, ShardTemplate>;

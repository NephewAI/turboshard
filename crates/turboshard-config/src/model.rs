//! The file's shape, before names are resolved.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use indexmap::IndexMap;
use schemars::generate::SchemaSettings;
use schemars::transform::RecursiveTransform;
use schemars::{JsonSchema, Schema};
use serde::{Deserialize, Serialize};
use turboshard_plan::{
    CapName, EnvTemplates, Event, MaxRunners, OverlayName, PoolName,
    ProfileName, TagRules, UnitRules, WeightRules,
};

use super::capability_definition::CapabilityDefinition;

mod non_empty;
mod pkl_schema_shape;
mod pool_config;
mod schema_version;
mod select_config;
mod task_overlay;

pub use non_empty::{FillableCollection, NonEmpty, PoolNames};
use pkl_schema_shape::PklSchemaShape;
pub use pool_config::PoolConfig;
pub use schema_version::SchemaVersion;
pub use select_config::SelectConfig;
pub use task_overlay::{OverlayExcept, TaskOverlay};

/// The file as written; resolving turns it into a `ResolvedConfig`.
#[derive(
    Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct RawConfig {
    /// The file format's version.
    pub version: SchemaVersion,
    /// What to run.
    pub turbo: TurboSettings,
    /// The most runners one run starts in a job group, 1 to 256.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<MaxRunners>,
    /// Which tasks a run keeps.
    #[serde(default)]
    pub select: SelectConfig,
    /// What a task can need.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=3))]
    pub capabilities: BTreeMap<CapName, CapabilityDefinition>,
    /// Durations for tasks the remote cache has none for.
    #[serde(default)]
    pub weights: WeightRules,
    /// Tags added to tasks by name, beside the ones in turbo.json.
    #[serde(default)]
    pub tags: TagRules,
    /// Which tasks share a shard.
    #[serde(default)]
    pub units: UnitRules,
    /// Where shards run, in order: it breaks priority and cost ties.
    #[generator(NonEmpty::<IndexMap<PoolName, PoolConfig>>::generate_filled())]
    pub pools: NonEmpty<IndexMap<PoolName, PoolConfig>>,
    /// Named sets of pools; `default` is every pool when left out.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub profiles: BTreeMap<ProfileName, PoolNames>,
    /// Environment set for every task in a shard.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub env: EnvTemplates,
    /// Extra environment for tasks tagged `env:<name>`.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub overlays: BTreeMap<OverlayName, TaskOverlay>,
    /// How a run behaves.
    #[serde(default)]
    pub run: RunSettings,
}

impl RawConfig {
    /// The config's JSON Schema, shaped for Pkl.
    #[must_use]
    pub fn generate_json_schema() -> Schema {
        SchemaSettings::draft2020_12()
            .with_transform(RecursiveTransform(PklSchemaShape))
            .into_generator()
            .into_root_schema_for::<Self>()
    }
}

/// What `turbo run` takes.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(deny_unknown_fields)]
pub struct TurboSettings {
    /// The tasks; one with no script is a group whose dependencies are planned.
    pub tasks: NonEmpty<Vec<String>>,
}

/// How a run behaves.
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
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
pub struct RunSettings {
    /// Events where a failed shard cancels the run.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub cancel_on_failure: Vec<Event>,
}

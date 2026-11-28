//! The file's shape, before names are resolved.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use indexmap::IndexMap;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{
    CapName, EnvTemplates, Event, MaxRunners, OverlayName, PoolName,
    ProfileName, UnitRules, WeightRules,
};

use super::capability::Capability;
use super::text::TurboTarget;

mod non_empty;
mod overlay;
mod pool;
mod select;
mod version;

pub use non_empty::{Many, NonEmpty, PoolNames};
pub use overlay::{Except, Overlay};
pub use pool::Pool;
pub use select::Select;
pub use version::Version;

/// The file as written; resolving turns it into a `Config`.
#[derive(
    Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct RawConfig {
    /// The file format's version.
    pub version: Version,
    /// What to run.
    pub turbo: Turbo,
    /// The most runners one run starts in a job group, 1 to 256.
    #[serde(default)]
    pub max: Option<MaxRunners>,
    /// Which tasks a run keeps.
    #[serde(default)]
    pub select: Select,
    /// What a task can need.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=3))]
    pub capabilities: BTreeMap<CapName, Capability>,
    /// Durations for tasks the remote cache has none for.
    #[serde(default)]
    pub weights: WeightRules,
    /// Which tasks share a shard.
    #[serde(default)]
    pub units: UnitRules,
    /// Where shards run, in order: it breaks priority and cost ties.
    #[generator(NonEmpty::<IndexMap<PoolName, Pool>>::filled())]
    pub pools: NonEmpty<IndexMap<PoolName, Pool>>,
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
    pub overlays: BTreeMap<OverlayName, Overlay>,
    /// How a run behaves.
    #[serde(default)]
    pub run: RunSettings,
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
pub struct Turbo {
    /// The tasks; one with no script is a group whose dependencies are planned.
    pub tasks: NonEmpty<Vec<TurboTarget>>,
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

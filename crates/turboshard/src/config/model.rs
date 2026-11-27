//! The file's shape: what `.github/turboshard.yml` holds, before names are resolved.

use std::collections::BTreeMap;
use std::fmt;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use indexmap::IndexMap;
use schemars::JsonSchema;
use serde::de;
use serde::{Deserialize, Deserializer, Serialize};
use turboshard_plan::{
    CapName, Cost, EnvTemplates, EnvVar, Event, JobGroup, Max, OnFull,
    OverlayName, PoolName, Priority, ProfileName, RunsOn, SelectRun, Selection,
    ShardProfile, TaskKey, Template, Uncacheable, Units, Weights,
};

use super::capability::Capability;
use super::capacity::Capacity;
use super::text::{BaseRef, TurboTarget};

/// The config's version, which is 1.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema, TypeGenerator,
)]
#[serde(transparent)]
pub struct Version(
    #[generator(1..=1u8)]
    #[schemars(range(min = 1, max = 1))]
    pub u8,
);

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
    pub max: Option<Max>,
    /// Which tasks a run keeps.
    #[serde(default)]
    pub select: Select,
    /// What a task can need.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=3))]
    pub capabilities: BTreeMap<CapName, Capability>,
    /// Durations for tasks the remote cache has none for.
    #[serde(default)]
    pub weights: Weights,
    /// Which tasks share a shard.
    #[serde(default)]
    pub units: Units,
    /// Where shards run, in order: it breaks priority and cost ties.
    #[generator(
        produce::<Vec<(_, _)>>()
            .with()
            .len(1usize..=3)
            .map_gen(|pairs| pairs.into_iter().collect::<IndexMap<_, _>>())
    )]
    pub pools: IndexMap<PoolName, Pool>,
    /// Named sets of pools; `default` is every pool when left out.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub profiles: BTreeMap<ProfileName, Vec<PoolName>>,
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
    /// The tasks; one with no script is a group, and its dependencies are planned.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    pub tasks: Vec<TurboTarget>,
}

/// Which tasks a run keeps.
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
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
pub struct Select {
    /// Which tasks stay: cache misses, affected ones or all.
    pub run: SelectRun,
    /// With `affected`, the ref to diff against; empty uses the pull request's base.
    pub base: Option<BaseRef>,
    /// What happens to tasks with `cache: false`.
    pub uncacheable: Uncacheable,
}

/// A pool of runners.
#[derive(
    Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Pool {
    /// A label, labels, a runner group, or a template.
    pub runs_on: RunsOn,
    /// The key of this pool's matrix in the matrices output.
    #[serde(default = "Pool::default_group")]
    pub group: JobGroup,
    /// Host capabilities the pool has.
    #[serde(default)]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub has: Vec<CapName>,
    /// Setup capabilities it never takes.
    #[serde(default)]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub refuses: Vec<CapName>,
    /// A fixed fleet's probe; none means no limit.
    #[serde(default)]
    pub capacity: Option<Capacity>,
    /// What a class does when its only pools are full fixed fleets.
    #[serde(default)]
    pub on_full: OnFull,
    /// Higher fills first.
    #[serde(default)]
    pub priority: Priority,
    /// Relative cost per runner-minute; breaks priority ties.
    #[serde(default)]
    pub cost: Cost,
    /// The size and speed of one runner.
    #[serde(default)]
    pub shard: ShardProfile,
}

/// Task ids an overlay skips: listed, or a template that renders to a list.
#[derive(
    Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TypeGenerator,
)]
#[serde(untagged)]
pub enum Except {
    /// Task ids.
    Ids(#[generator(produce::<Vec<_>>().with().len(0usize..=2))] Vec<TaskKey>),
    /// Space-separated task ids, filled from the `vars` input.
    Template(Template),
}

/// Extra environment for the tasks that ask for it.
#[derive(
    Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Overlay {
    /// Applies when this renders to something other than empty or `false`; always when absent.
    #[serde(default)]
    pub when: Option<Template>,
    /// Task ids the overlay skips.
    #[serde(default)]
    pub except: Except,
    /// Variables it sets; each must be in the task's `passThroughEnv`.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub set: BTreeMap<EnvVar, Template>,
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

impl Default for Select {
    fn default() -> Self {
        let Selection { run, uncacheable } = Selection::default();
        Self {
            run,
            base: None,
            uncacheable,
        }
    }
}

impl Default for Except {
    fn default() -> Self {
        Self::Ids(Vec::new())
    }
}

impl Select {
    /// The planner's selection.
    #[must_use]
    pub fn selection(&self) -> Selection {
        Selection {
            run: self.run,
            uncacheable: self.uncacheable,
        }
    }
}

impl Pool {
    /// The job group of a pool that names none.
    #[must_use]
    pub fn default_group() -> JobGroup {
        JobGroup::from("default")
    }
}

/// The ways a version is wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the version must be 1, the only version there is")]
pub struct VersionError;

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        match u8::deserialize(de)? {
            1 => Ok(Self(1)),
            _ => Err(de::Error::custom(VersionError)),
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Overlay {
    /// Every template the overlay holds.
    pub fn templates(&self) -> impl Iterator<Item = &Template> {
        let except = match &self.except {
            Except::Template(template) => Some(template),
            Except::Ids(_) => None,
        };
        self.when.iter().chain(except).chain(self.set.values())
    }
}

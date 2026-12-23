//! The raw config as deserialized from the file, before any names are resolved.

use std::collections::BTreeMap;
use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use indexmap::IndexMap;
use schemars::generate::SchemaSettings;
use schemars::transform::RecursiveTransform;
use schemars::{JsonSchema, Schema};
use serde::{Deserialize, Serialize};
use serde_with::{DurationSeconds, serde_as};
use turboshard_plan::{
    BatchRules, CapName, EnvTemplates, Event, FailureRates, FailureThreshold,
    MaxRunners, OverlayName, PoolName, ProfileName, SparseCheckout, TaskRam,
    TracesConfig, UnitRules, WeightRules,
};

use crate::capability::definition::CapabilityDefinition;
use crate::capability::plan_hook::PlanHook;
use crate::model::non_empty::{NonEmpty, PoolNames};
use crate::model::overlay::TaskOverlay;
use crate::model::pool::PoolConfig;
use crate::model::select::SelectConfig;

pub(crate) mod capacity;
pub(crate) mod non_empty;
pub(crate) mod overlay;
mod pkl_schema_shape;
pub(crate) mod pool;
pub(crate) mod select;

use pkl_schema_shape::PklSchemaShape;

/// # Raw Config File
///
/// The config file exactly as the user wrote it, before names are resolved.
/// Loading turns it into a resolved config that the planner reads.
#[serde_as]
#[derive(
    Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct RawConfig {
    /// The turbo tasks to plan; a task with no script is a group whose
    /// dependencies are planned instead.
    pub tasks: NonEmpty<Vec<String>>,
    /// The most runners one run may start in a job group, from 1 to 256; `None`
    /// leaves the cap unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<MaxRunners>,
    /// The time, in whole seconds, that each shard should finish within. With
    /// it, pools whose `cost` is 0 take work up to it before any paid pool
    /// does; `None` leaves the shards evenly packed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde_as(as = "Option<DurationSeconds>")]
    #[generator(
        produce::<Option<u16>>()
            .map_gen(|s| s.map(|s| Duration::from_secs(u64::from(s))))
    )]
    pub wall_target_seconds: Option<Duration>,
    /// The least planned work, in whole seconds, that each runner of an `auto`
    /// group should get, so that a small run plans a few full shards rather
    /// than many near-empty ones that each pay the job's start-up on a fixed
    /// fleet. A group gets at most its planned seconds, scaled by the pool's
    /// `time-factor`, divided by this many runners, and at least one. Zero sets
    /// no minimum. The default is 300.
    #[serde(default = "RawConfig::give_default_min_shard")]
    #[serde_as(as = "DurationSeconds")]
    #[generator(
        produce::<u16>().map_gen(|s| Duration::from_secs(u64::from(s)))
    )]
    pub min_shard_seconds: Duration,
    /// The rules that choose which planned tasks a run keeps.
    #[serde(default)]
    pub select: SelectConfig,
    /// The capabilities a task can need, keyed by capability name. A task tag
    /// `needs:<name>` waits for the capability's setup, and a tag
    /// `before:<name>` makes the task end before the setup starts, in a shard
    /// that runs both.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=3))]
    pub capabilities: BTreeMap<CapName, CapabilityDefinition>,
    /// The setup capabilities that turbo itself needs before it can start any
    /// task, such as the one that provides its package manager; turbo's run
    /// waits for them and sees their exports.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub before_tasks: Vec<CapName>,
    /// The hooks that `plan` runs while it hashes, keyed by hook name; each is
    /// a list of workflow steps whose `GITHUB_OUTPUT` writes decide or pass on
    /// values.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub plan_hooks: BTreeMap<CapName, PlanHook>,
    /// Fallback durations for tasks that turbo has no recorded duration for.
    #[serde(default)]
    pub weights: WeightRules,
    /// The chance that each task fails, keyed by task name or `package#task`
    /// id, with a `default` for the rest; tasks cheap per failure start first.
    #[serde(default)]
    pub failure_rates: FailureRates,
    /// The cost per failure in seconds, a task's duration over its failure
    /// chance, under which a task starts before the others; 0 turns the
    /// ordering off.
    #[serde(default)]
    pub failure_threshold: FailureThreshold,
    /// The memory that each task needs at its peak, in whole gigabytes, keyed
    /// by task name or `package#task` id, with a `default` for the rest. A
    /// runner then starts a task only when it fits beside the running ones in
    /// its `cpus` times `ram-per-cpu`. Left out, no task waits for memory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task_ram: Option<TaskRam>,
    /// The rules that group tasks so they run in the same shard.
    #[serde(default)]
    pub units: UnitRules,
    /// The tasks that run as one tool invocation per shard, keyed by task
    /// name; a task name left out never runs in a batch.
    #[serde(default)]
    pub batch: BatchRules,
    /// Whether sampled runs record the files each task reads, and which tasks
    /// they trace; left out, no run records.
    #[serde(default)]
    pub traces: TracesConfig,
    /// Gives each shard job a sparse checkout of only what its tasks read; the
    /// `base` lists the paths every task may read. Left out, every shard checks
    /// out the whole repository.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sparse_checkout: Option<SparseCheckout>,
    /// The runner pools that shards run on, keyed by pool name; the order
    /// breaks ties in priority and cost.
    #[generator(NonEmpty::<IndexMap<PoolName, PoolConfig>>::generate_filled())]
    pub pools: NonEmpty<IndexMap<PoolName, PoolConfig>>,
    /// Named subsets of the pools; a profile named `default` is every pool when
    /// the file leaves it out.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub profiles: BTreeMap<ProfileName, PoolNames>,
    /// Environment variables, as templates, that every task in a shard
    /// receives.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub env: EnvTemplates,
    /// Extra environment for tasks tagged `env:<name>`, keyed by that name.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub overlays: BTreeMap<OverlayName, TaskOverlay>,
    /// The GitHub events on which a failed shard cancels the rest of the run;
    /// empty means it never does.
    #[serde(default)]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub cancel_on_failure: Vec<Event>,
}

impl RawConfig {
    /// Gives the default `min-shard-seconds`, which is five minutes.
    const fn give_default_min_shard() -> Duration {
        Duration::from_secs(300)
    }

    /// # Config JSON Schema
    ///
    /// Generates the JSON Schema of the config file, adjusted so that Pkl can
    /// read it.
    #[must_use]
    pub fn generate_json_schema() -> Schema {
        SchemaSettings::draft2020_12()
            .with_transform(RecursiveTransform(PklSchemaShape))
            .into_generator()
            .into_root_schema_for::<Self>()
    }
}

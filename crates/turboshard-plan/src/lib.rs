//! Plans Turborepo tasks into shards, with no I/O, clock or randomness.

mod assemble;
mod cache;
mod capability;
mod classes;
mod context;
mod defer;
mod error;
mod explain;
mod facts;
mod free;
mod graph;
mod layout;
mod matrix;
mod max;
mod names;
mod note;
mod overlay;
mod pack;
mod placement;
mod plan;
mod pool;
mod prepared;
mod profile;
mod request;
mod routing;
mod rules;
mod runner_count;
mod select;
mod selection;
mod shard;
mod tag;
mod task;
mod template;
mod time;
mod unit_rules;
mod units;
mod weigh;
mod weights;

pub mod examples;

pub use cache::{
    CacheForce, CacheState, OtherPlan, RecordedDuration, SampleStep, TaskSample,
};
pub use capability::{CapabilityKind, CapabilitySet};
pub use context::{
    RunAttempt, RunContext, RunId, ShardIndex, TemplateContext, TemplateVars,
};
pub use error::{
    ClassCount, CommaList, ErrorKind, PlanError, TaskCount, UnservedTask,
};
pub use explain::{PlanStep, StepReason, TaskExplanation};
pub use free::{
    FreeFleet, FreeRunners, ProbeResult, RunnerConnection, RunnerJobState,
    RunnerReserve, RunnerState,
};
pub use matrix::{CapFlag, GroupMatrices, MatrixEntry, MatrixTask};
pub use max::{MATRIX_LIMIT, MaxError, MaxRunners};
pub use names::*;
pub use note::PlanNote;
pub use overlay::{EnvOverlay, EnvTemplates, OverlayMap};
pub use pack::{RunnerLane, UnitDemand, UnitPacking};
pub use placement::{PlacedRunners, PoolSlot, RunnerPlacement};
pub use plan::{
    GroupSummary, MatrixBytes, PlanJson, PlanVersion, PlannedTask, PoolUse,
    ReportCount, ShardPlan, ShardRef, SkippedTasks,
};
pub use pool::{
    FleetKind, OnFull, PoolPriority, RenderedRunsOn, RunnerCost, RunnerPool,
    RunsOn,
};
pub use profile::{
    BadSpeed, CpuCount, NotPositive, RamPerCpu, RunnerRam, RunnerSpeed,
    ShardProfile, TaskConcurrency, TaskWorkers,
};
pub use request::PlanRequest;
pub use routing::{PoolIndex, RoutingClass, UnitIndex};
pub use runner_count::RunnerCount;
pub use select::TaskVerdict;
pub use selection::{SelectRun, SelectSettings, UncacheableRule};
pub use shard::RunnerShard;
pub use tag::TaskTag;
pub use task::{
    AffectedScope, CachePolicy, ListingStatus, ScriptPresence, TaskKey,
    TaskKeyError, TurboTask,
};
pub use template::{
    OverlayCondition, ShardTemplate, TemplateError, TemplatePart, TemplateVar,
};
pub use time::{DurationMillis, DurationSeconds};
pub use unit_rules::{SamePackage, UnitRules};
pub use units::ShardUnit;
pub use weigh::{RuleIndex, TaskWeight, WeightSource};
pub use weights::{
    FallbackRule, MatcherCount, RuleError, RuleMatcher, WeightRules,
};

//! Plans Turborepo tasks into shards, with no I/O, clock or randomness.

mod assemble;
mod cache;
mod capability_set;
mod duration;
mod env_overlay;
mod free_fleet;
mod matrix_entry;
mod max_runners;
mod names;
mod placed_runners;
mod plan_error;
mod plan_layout;
mod plan_note;
mod plan_request;
mod plan_rules;
mod prepared_request;
mod routing_class;
mod rule_matcher;
mod runner_count;
mod runner_pool;
mod runner_shard;
mod select_settings;
mod selected_tasks;
mod shard_count;
mod shard_plan;
mod shard_profile;
mod shard_template;
mod shard_unit;
mod tag_rules;
mod task;
mod task_explanation;
mod task_tag;
mod task_weight;
mod template_context;
mod unit_packing;
mod unit_rules;
mod weight_rules;

mod examples;

pub use cache::{CacheForce, CacheState, OtherPlan, RecordedDuration};
pub use capability_set::{CapabilityKind, CapabilitySet};
pub use env_overlay::{EnvOverlay, EnvTemplates, OverlayMap};
pub use free_fleet::{
    FreeFleet, FreeRunners, ProbeResult, RunnerConnection, RunnerJobState,
    RunnerReserve, RunnerState,
};
pub use matrix_entry::{CapFlag, GroupMatrices, MatrixEntry, MatrixTask};
pub use max_runners::{MATRIX_LIMIT, MaxError, MaxRunners};
pub use names::*;
pub use plan_error::{
    ClassCount, CommaList, PlanError, TaskCount, UnservedTask,
};
pub use plan_note::PlanNote;
pub use task_explanation::{PlanStep, StepReason, TaskExplanation};
pub use template_context::{
    RunAttempt, RunContext, RunId, ShardIndex, TemplateContext, TemplateVars,
};

pub use duration::{DurationMillis, DurationSeconds};
pub use plan_request::PlanRequest;
pub use rule_matcher::{MatcherCount, RuleError, RuleMatcher};
pub use runner_count::RunnerCount;
pub use runner_pool::{
    FleetKind, OnFull, PoolPriority, RenderedRunsOn, RunnerCost, RunnerPool,
    RunsOn, RunsOnGroup,
};
pub use runner_shard::RunnerShard;
pub use select_settings::{SelectRun, SelectSettings, UncacheableRule};
pub use selected_tasks::TaskVerdict;
pub use shard_count::{ShardCount, ShardCountError};
pub use shard_plan::{
    GroupSummary, PlanJson, PlanVersion, PlannedTask, PoolUse, ReportCount,
    ShardPlan, ShardRef, SkippedTasks,
};
pub use shard_profile::{
    BadSpeedError, CpuCount, NotPositiveError, RamPerCpu, RunnerRam,
    RunnerSpeed, ShardProfile, TaskConcurrency, TaskWorkers,
};
pub use shard_template::{
    OverlayCondition, ShardTemplate, TemplateError, TemplatePart, TemplateVar,
};
pub use shard_unit::{ShardUnit, UnitIndex};
pub use tag_rules::{TagRule, TagRules};
pub use task::{
    AffectedScope, CachePolicy, ListingStatus, ScriptPresence, TaskIndex,
    TaskKey, TaskKeyError, TaskList, TaskListError, TurboTask,
};
pub use task_tag::TaskTag;
pub use task_weight::{RuleIndex, TaskWeight, WeightSource};
pub use unit_rules::{SamePackage, UnitRules};
pub use weight_rules::{FallbackRule, WeightRules};

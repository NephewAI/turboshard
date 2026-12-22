//! The turboshard planner: turns Turborepo tasks, runner pools and rules into
//! shards.
//!
//! The crate does no I/O, reads no clock and uses no randomness, so the same
//! request always yields the same plan. The binary crate supplies every input
//! and consumes the resulting plan.

mod duration;
mod error;
mod names;
mod no_strays;
mod plan_note;
mod request;
mod rules;
mod runners;
mod shards;
mod tasks;

#[cfg(test)]
mod lib_tests;

pub use error::PlanError;
pub use error::counts::UnservedTask;
pub use names::*;
pub use no_strays::NoStrays;
pub use plan_note::PlanNote;
pub use request::cache::{CacheForce, CacheState, OtherPlan, RecordedDuration};
pub use request::overlay::{EnvOverlay, EnvTemplates, OverlayMap};
pub use request::plan::PlanRequest;
pub use request::sparse::{
    PackageShare, PackageShareError, SparseCheckout, SparseExtra,
    SparsePattern, SparsePatternError, WorkspaceLayout,
};
pub use request::traces::TraceMatches;
pub use rules::batch::{
    BatchCommand, BatchDefinition, BatchFailOn, BatchFormat, BatchRules,
    BatchScript, BatchSizeError, BatchTail, BatchTextError, MaxBatchMembers,
};
pub use rules::failure::{
    FailureProbability, FailureProbabilityError, FailureRates,
    FailureThreshold, RateKey,
};
pub use rules::misses::{
    MissCap, MissCapError, MissCount, MissLimit, MissLimitError,
};
pub use rules::select::{SelectRun, SelectSettings, UncacheableRule};
pub use rules::traces::{SampleRate, SampleRateError, TraceSkip, TracesConfig};
pub use rules::units::UnitRules;
pub use rules::weights::WeightRules;
pub use runners::capabilities::{CapabilityKind, CapabilitySet};
pub use runners::count::RunnerCount;
pub use runners::fleet::{
    FleetCensus, FleetQueue, FreeFleet, FreeRunners, ProbeResult, QueuedJob,
    RunnerConnection, RunnerJobState, RunnerReserve, RunnerState,
};
pub use runners::max::MaxRunners;
pub use runners::pool::{
    FleetKind, OnFull, PoolCheckout, PoolPriority, RenderedRunsOn, RunnerCost,
    RunnerPool, RunsOn,
};
pub use runners::profile::{
    CpuCount, PairSpeed, RunnerRam, ShardProfile, TaskConcurrency, TaskWorkers,
    TimeFactor, TimeFactorError,
};
pub use shards::context::{
    RunAttempt, RunContext, RunId, ShardIndex, TemplateContext, TemplateVars,
};
pub use shards::count::ShardCount;
pub use shards::matrix::{
    CapFlag, GroupMatrices, MatrixEntry, MatrixTask, PlanLocation, PlanStep,
    PlanStore, RoutedShard, ShardList, TaskPromotion,
};
pub use shards::plan::{
    LeftOutput, OutputBytes, OutputsError, ReportCount, RoutedOutputs,
    ShardPlan, SkippedTasks, TracedTask,
};
pub use shards::template::{ShardTemplate, TemplateVar};
pub use tasks::end::TaskEnd;
pub use tasks::input::{
    AffectedScope, CachePolicy, ListingStatus, ScriptPresence, TaskHashParts,
    TaskIndex, TaskKey, TaskList, TurboTask,
};
pub use tasks::tag::{BeforeTagError, TaskTag};

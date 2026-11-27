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

pub use cache::{CacheState, Force, OtherPlan, Recorded, Sample};
pub use capability::{Capabilities, CapabilityKind};
pub use context::{
    RunAttempt, RunContext, RunId, ShardIndex, TemplateContext, Vars,
};
pub use error::{ClassCount, ErrorKind, List, PlanError, TaskCount, Unserved};
pub use explain::{Explanation, Reason, Step};
pub use free::{
    Activity, Connection, Free, FreeRunners, Probed, Reserve, RunnerState,
};
pub use matrix::{Flag, Matrices, MatrixEntry, MatrixTask};
pub use max::{MATRIX_LIMIT, Max, MaxError};
pub use names::*;
pub use note::Note;
pub use overlay::{EnvTemplates, Overlay, Overlays};
pub use pack::{Demand, Lane, Packing};
pub use placement::{PlacedRunners, Placement, Slot};
pub use plan::{
    Count, GroupSummary, Json, MatrixLimit, Plan, PlanVersion, PlannedTask,
    PoolUse, ShardRef, Skipped,
};
pub use pool::{Cost, Fleet, OnFull, Pool, Priority, RenderedRunsOn, RunsOn};
pub use profile::{
    BadSpeed, Concurrency, Cpus, NotPositive, Ram, RamPerCpu, ShardProfile,
    Speed, Workers,
};
pub use request::PlanRequest;
pub use routing::{Class, PoolIndex, UnitIndex};
pub use runner_count::{GroupMilliseconds, RunnerCount};
pub use select::Verdict;
pub use selection::{SelectRun, Selection, Uncacheable};
pub use shard::Shard;
pub use tag::Tag;
pub use task::{
    Cacheable, Listing, Scope, Script, Task, TaskKey, TaskKeyError,
};
pub use template::{Condition, Part, Template, TemplateError, Var};
pub use time::{Milliseconds, Seconds};
pub use unit_rules::{SamePackage, Units};
pub use units::Unit;
pub use weigh::{RuleIndex, Weight, WeightSource};
pub use weights::{FallbackRule, Matcher, MatcherCount, RuleError, Weights};

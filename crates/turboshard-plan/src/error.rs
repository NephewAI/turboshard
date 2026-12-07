//! The planner's one error type.

use itertools::Itertools;

mod counts;

use crate::max_runners::MaxRunners;
use crate::names::{
    CapName, EnvVar, InputText, JobGroup, OverlayName, PoolName, ReasonText,
    TemplateVariable,
};
use crate::shard_plan::ReportCount;
use crate::task::{TaskIndex, TaskKey};

pub use counts::UnservedTask;

/// Why a request can't be planned.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlanError {
    /// A `needs:` tag names no capability.
    #[error(
        "unknown capability `{name}` in tag `needs:{name}` on {task}; \
         known capabilities: {}. \
         Fix the tag, or add it under `capabilities`",
        .known.iter().join(", ")
    )]
    UnknownCapability {
        /// The name in the tag.
        name: CapName,
        /// The task whose tags carry it.
        task: TaskKey,
        /// Every capability the config knows.
        known: Vec<CapName>,
    },
    /// A `pool:` tag names no pool of the profile.
    #[error(
        "unknown pool `{name}` in tag `pool:{name}` on {task}; \
         the profile's pools are {}. \
         Fix the tag, or add the pool to the profile",
        .pools.iter().join(", ")
    )]
    UnknownPool {
        /// The name in the tag.
        name: PoolName,
        /// The task whose tags carry it.
        task: TaskKey,
        /// The pools the plan may use.
        pools: Vec<PoolName>,
    },
    /// An `env:` tag names no overlay.
    #[error(
        "unknown overlay `{name}` in tag `env:{name}` on {task}. \
         Fix the tag, or add it under `overlays`"
    )]
    UnknownOverlay {
        /// The name in the tag.
        name: OverlayName,
        /// The task whose tags carry it.
        task: TaskKey,
    },
    /// An overlay sets a variable the task doesn't pass through.
    #[error(
        "overlay `{overlay}` sets `{variable}` for {task}, \
         which doesn't list it in passThroughEnv. \
         Add it to the task's passThroughEnv in turbo.json, \
         or drop it from the overlay"
    )]
    OverlayOutsidePassThrough {
        /// The overlay.
        overlay: OverlayName,
        /// The variable it sets.
        variable: EnvVar,
        /// The tagged task.
        task: TaskKey,
    },
    /// A template with a stray brace or a bad variable name.
    #[error("template `{template}` is malformed: {reason}")]
    MalformedTemplate {
        /// The template as written.
        template: InputText,
        /// What is wrong with it, and how to write it.
        reason: ReasonText,
    },
    /// A variable that is neither built in nor in the `vars` input.
    #[error(
        "unknown variable `{name}` in template `{template}`; \
         set it in the vars input, or use one of run_id, run_attempt, sha, \
         event, group, pool, index, cpus, ram, concurrency, workers"
    )]
    UnknownVariable {
        /// The template as written.
        template: InputText,
        /// The variable.
        name: TemplateVariable,
    },
    /// A `needs.` or `has.` variable naming no capability the config has.
    #[error(
        "unknown capability `{name}` in template `{template}`; \
         define it under capabilities"
    )]
    UnknownTemplateCapability {
        /// The template as written.
        template: InputText,
        /// The capability.
        name: CapName,
    },
    /// A word of a rendered `except` that is no task id.
    #[error(
        "`{word}` in the rendering of `{template}` is not a task id; \
         write `package#task`"
    )]
    BadTaskId {
        /// The template as written.
        template: InputText,
        /// The word.
        word: InputText,
    },
    /// The keys don't ascend, so a position isn't the key's rank.
    #[error(
        "task {0} is not after the task before it in key order; \
         sort the tasks by key"
    )]
    UnorderedTasks(TaskKey),
    /// A dependency points past the last task.
    #[error(
        "task {task} depends on position {index:?}, past the last task; \
         list only tasks that are in the request"
    )]
    DependencyOutOfRange {
        /// The task that lists it.
        task: TaskKey,
        /// The position it names.
        index: TaskIndex,
    },
    /// A task depends on itself.
    #[error("task {0} depends on itself; remove it from its own dependencies")]
    SelfDependency(TaskKey),
    /// Tasks need what no eligible pool offers.
    #[error(
        "{} task(s) have no eligible pool: {}. \
         add the missing host capabilities to a pool's `has`, \
         remove a refusal, or add a pool to the profile",
        .tasks.len(),
        .tasks.iter().join(", ")
    )]
    NoEligiblePool {
        /// The tasks and their needs.
        tasks: Vec<UnservedTask>,
    },
    /// The plan couldn't be written as JSON.
    #[error("couldn't write the plan as JSON: {0}")]
    Json(String),
    /// A group has more classes than its cap has runners.
    #[error(
        "max is {max}, below the {classes} classes in group `{group}`, \
         and classes never share a runner. Raise max to at least {classes}"
    )]
    CapBelowClasses {
        /// The job group.
        group: JobGroup,
        /// How many classes it has.
        classes: ReportCount,
        /// The cap.
        max: MaxRunners,
    },
    /// A class's only pools are full fixed fleets, under `on-full: fail`.
    #[error(
        "every eligible pool for group `{group}` is a full fixed fleet \
         ({}) and on-full is fail. \
         Wait for runners, or set on-full: queue",
        .pools.iter().join(", ")
    )]
    AllFleetsFull {
        /// The job group.
        group: JobGroup,
        /// The full pools.
        pools: Vec<PoolName>,
    },
}

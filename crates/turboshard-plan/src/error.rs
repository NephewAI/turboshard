//! The error type the planner returns when a request cannot be planned.

use itertools::Itertools;

pub(crate) mod counts;

use crate::names::{
    CapName, EnvVar, InputText, JobGroup, OverlayName, PoolName, ReasonText,
    TemplateVariable,
};
use crate::runners::max::MaxRunners;
use crate::shards::plan::ReportCount;
use crate::tasks::input::{TaskIndex, TaskKey};

/// # Plan Error
///
/// The reason a [`PlanRequest`](crate::PlanRequest) cannot be planned. Each
/// variant carries the names and tasks involved, and its message tells the user
/// how to fix the input.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlanError {
    /// A `needs:` tag names a capability that the config does not define.
    #[error(
        "unknown capability `{name}` in tag `needs:{name}` on {task}; \
         known capabilities: {}. \
         Fix the tag, or add it under `capabilities`",
        .known.iter().join(", ")
    )]
    UnknownCapability {
        /// The capability name written in the tag.
        name: CapName,
        /// The task whose tags contain the unknown name.
        task: TaskKey,
        /// Every capability name the config defines.
        known: Vec<CapName>,
    },
    /// A `before:` tag is unusable.
    #[error(transparent)]
    BeforeTag(#[from] crate::tasks::tag::BeforeTagError),
    /// A `pool:` tag names a pool that the profile does not contain.
    #[error(
        "unknown pool `{name}` in tag `pool:{name}` on {task}; \
         the profile's pools are {}. \
         Fix the tag, or add the pool to the profile",
        .pools.iter().join(", ")
    )]
    UnknownPool {
        /// The pool name written in the tag.
        name: PoolName,
        /// The task whose tags contain the unknown name.
        task: TaskKey,
        /// The pools that the plan may use.
        pools: Vec<PoolName>,
    },
    /// An `env:` tag names an overlay that the config does not define.
    #[error(
        "unknown overlay `{name}` in tag `env:{name}` on {task}. \
         Fix the tag, or add it under `overlays`"
    )]
    UnknownOverlay {
        /// The overlay name written in the tag.
        name: OverlayName,
        /// The task whose tags contain the unknown name.
        task: TaskKey,
    },
    /// An overlay sets a variable that the task does not list in its
    /// `passThroughEnv`.
    #[error(
        "overlay `{overlay}` sets `{variable}` for {task}, \
         which doesn't list it in passThroughEnv. \
         Add it to the task's passThroughEnv in turbo.json, \
         or drop it from the overlay"
    )]
    OverlayOutsidePassThrough {
        /// The overlay that sets the variable.
        overlay: OverlayName,
        /// The environment variable the overlay sets.
        variable: EnvVar,
        /// The task that carries the overlay's `env:` tag.
        task: TaskKey,
    },
    /// A template contains a stray brace or a variable name that is not valid.
    #[error("template `{template}` is malformed: {reason}")]
    MalformedTemplate {
        /// The template exactly as the user wrote it.
        template: InputText,
        /// What is wrong with the template and how to write it correctly.
        reason: ReasonText,
    },
    /// A template names a variable that is neither built in nor set in the
    /// `vars` input.
    #[error(
        "unknown variable `{name}` in template `{template}`; \
         set it in the vars input, or use one of run_id, run_attempt, sha, \
         event, group, pool, index, cpus, ram, concurrency, workers"
    )]
    UnknownVariable {
        /// The template exactly as the user wrote it.
        template: InputText,
        /// The unknown variable name.
        name: TemplateVariable,
    },
    /// A `needs.` or `has.` template variable names a capability that the
    /// config does not define.
    #[error(
        "unknown capability `{name}` in template `{template}`; \
         define it under capabilities"
    )]
    UnknownTemplateCapability {
        /// The template exactly as the user wrote it.
        template: InputText,
        /// The unknown capability name.
        name: CapName,
    },
    /// A word in a rendered `except` template is not a `package#task`
    /// identifier.
    #[error("`{word}` in `{template}` is no task id; write `package#task`")]
    BadTaskId {
        /// The template exactly as the user wrote it.
        template: InputText,
        /// The word that is not a task identifier.
        word: InputText,
    },
    /// The task list is not sorted by key, so a task's position is not its rank
    /// by key.
    #[error("task {0} is not after the task before it in key order")]
    UnorderedTasks(TaskKey),
    /// A task depends on a position beyond the end of the task list.
    #[error("task {task} depends on position {index:?}, past the last task")]
    DependencyOutOfRange {
        /// The task that lists the dependency.
        task: TaskKey,
        /// The out-of-range position the dependency names.
        index: TaskIndex,
    },
    /// A task lists its own position among its dependencies.
    #[error("task {0} depends on itself; remove it from its own dependencies")]
    SelfDependency(TaskKey),
    /// Some tasks need capabilities that no eligible pool offers.
    #[error(
        "no eligible pool for {}. Add the missing host capabilities to a \
         pool's `has`, remove a refusal, or add a pool to the profile",
        .tasks.iter().join(", ")
    )]
    NoEligiblePool {
        /// The tasks that no pool can take, each with the capabilities it
        /// needs.
        tasks: Vec<counts::UnservedTask>,
    },
    /// The plan could not be serialized as JSON.
    #[error("couldn't write the plan as JSON: {0}")]
    Json(String),
    /// A job group has more task classes than its runner cap allows, and
    /// classes never share a runner.
    #[error(
        "max is {max}, below the {classes} classes in group `{group}`, \
         and classes never share a runner. Raise max to at least {classes}"
    )]
    CapBelowClasses {
        /// The job group that is over its cap.
        group: JobGroup,
        /// The number of task classes in the group.
        classes: ReportCount,
        /// The maximum number of runners the group may start.
        max: MaxRunners,
    },
    /// Every eligible pool for a class is a full fixed fleet, and the profile
    /// sets `on-full: fail`.
    #[error(
        "every eligible pool for group `{group}` is a full fixed fleet \
         ({}) and on-full is fail. \
         Wait for runners, or set on-full: queue",
        .pools.iter().join(", ")
    )]
    AllFleetsFull {
        /// The job group whose pools are all full.
        group: JobGroup,
        /// The fixed-fleet pools that have no free runner.
        pools: Vec<PoolName>,
    },
}

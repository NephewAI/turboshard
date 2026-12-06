//! The planner's one error type.

use itertools::Itertools;

mod counts;

use crate::max_runners::MaxRunners;
use crate::names::{
    CapName, EnvVar, JobGroup, OverlayName, PoolName, ReasonText,
};
use crate::shard_plan::ReportCount;
use crate::shard_template::TemplateError;
use crate::task::TaskKey;

pub use counts::UnservedTask;

/// Why a request can't be planned.
#[derive(Debug, thiserror::Error)]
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
    /// A template doesn't parse or can't render.
    #[error(transparent)]
    Template(#[from] TemplateError),
    /// Tasks need what no eligible pool offers.
    #[error(
        "{count} task(s) have no eligible pool: {}. {fix}",
        .tasks.iter().join(", ")
    )]
    NoEligiblePool {
        /// How many tasks.
        count: ReportCount,
        /// The tasks and their needs.
        tasks: Vec<UnservedTask>,
        /// What to change.
        fix: ReasonText,
    },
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
    /// The plan couldn't be written as JSON.
    #[error("couldn't write the plan as JSON")]
    Json(#[from] serde_json::Error),
}

#[cfg(test)]
mod tests;

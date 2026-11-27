//! The planner's one error type.

use std::fmt;

use bolero_generator::{TypeGenerator, produce};
use serde::Serialize;

use crate::max::Max;
use crate::names::{
    CapName, EnvVar, JobGroup, OverlayName, PoolName, ReasonText,
};
use crate::task::TaskKey;
use crate::template::TemplateError;

/// Names joined with commas, for messages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TypeGenerator)]
pub struct List<T>(
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))] pub Vec<T>,
);

/// A count of tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TypeGenerator)]
pub struct TaskCount(pub u32);

/// A count of routing classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TypeGenerator)]
pub struct ClassCount(pub u16);

/// A task no pool can take, and what it needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TypeGenerator)]
pub struct Unserved {
    /// The task.
    pub task: TaskKey,
    /// The capabilities it needs.
    pub needs: List<CapName>,
}

/// What kind of failure an error is, so the binary can pick an exit code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// A config, tag, template or input mistake: exit 2.
    Config,
    /// No pool can take the work, or the cap or the fleets stop it: exit 3.
    Routing,
    /// Anything else: exit 70.
    Internal,
}

/// Why a request can't be planned.
#[derive(Debug, thiserror::Error)]
pub enum PlanError {
    /// A `needs:` tag names no capability.
    #[error(
        "unknown capability `{name}` in tag `needs:{name}` on {task}; known capabilities: {known}. Fix the tag, or add it under `capabilities`"
    )]
    UnknownCapability {
        /// The name in the tag.
        name: CapName,
        /// The task whose tags carry it.
        task: TaskKey,
        /// Every capability the config knows.
        known: List<CapName>,
    },
    /// A `pool:` tag names no pool of the profile.
    #[error(
        "unknown pool `{name}` in tag `pool:{name}` on {task}; the profile's pools are {pools}. Fix the tag, or add the pool to the profile"
    )]
    UnknownPool {
        /// The name in the tag.
        name: PoolName,
        /// The task whose tags carry it.
        task: TaskKey,
        /// The pools the plan may use.
        pools: List<PoolName>,
    },
    /// An `env:` tag names no overlay.
    #[error(
        "unknown overlay `{name}` in tag `env:{name}` on {task}. Fix the tag, or add it under `overlays`"
    )]
    UnknownOverlay {
        /// The name in the tag.
        name: OverlayName,
        /// The task whose tags carry it.
        task: TaskKey,
    },
    /// An overlay sets a variable the task doesn't pass through.
    #[error(
        "overlay `{overlay}` sets `{variable}` for {task}, which doesn't list it in passThroughEnv. Add it to the task's passThroughEnv in turbo.json, or drop it from the overlay"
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
    #[error("{count} task(s) have no eligible pool: {tasks}. {fix}")]
    NoEligiblePool {
        /// How many tasks.
        count: TaskCount,
        /// The tasks and their needs.
        tasks: List<Unserved>,
        /// What to change.
        fix: ReasonText,
    },
    /// A group has more classes than its cap has runners.
    #[error(
        "max is {max}, below the {classes} classes in group `{group}`, and classes never share a runner. Raise max to at least {classes}"
    )]
    CapBelowClasses {
        /// The job group.
        group: JobGroup,
        /// How many classes it has.
        classes: ClassCount,
        /// The cap.
        max: Max,
    },
    /// A class's only pools are fixed fleets with nothing free, under `on-full: fail`.
    #[error(
        "every eligible pool for group `{group}` is a full fixed fleet ({pools}) and on-full is fail. Wait for runners, or set on-full: queue"
    )]
    AllFleetsFull {
        /// The job group.
        group: JobGroup,
        /// The full pools.
        pools: List<PoolName>,
    },
    /// The plan couldn't be written as JSON.
    #[error("couldn't write the plan as JSON: {0}")]
    Json(#[from] serde_json::Error),
}

impl PlanError {
    /// The class of failure, for the exit code.
    #[must_use]
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::UnknownCapability { .. }
            | Self::UnknownPool { .. }
            | Self::UnknownOverlay { .. }
            | Self::OverlayOutsidePassThrough { .. }
            | Self::Template(_) => ErrorKind::Config,
            Self::NoEligiblePool { .. }
            | Self::CapBelowClasses { .. }
            | Self::AllFleetsFull { .. } => ErrorKind::Routing,
            Self::Json(_) => ErrorKind::Internal,
        }
    }
}

impl<T: fmt::Display> fmt::Display for List<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut items = self.0.iter();
        if let Some(first) = items.next() {
            write!(f, "{first}")?;
        }
        items.try_for_each(|item| write!(f, ", {item}"))
    }
}

impl fmt::Display for TaskCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl fmt::Display for ClassCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl fmt::Display for Unserved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} needs {}", self.task, self.needs)
    }
}

#[cfg(test)]
mod tests;

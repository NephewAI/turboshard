//! The [`PlanNote`] type, which holds warnings the plan carries without
//! failing.

use std::fmt;
use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator};
use serde::Serialize;
use serde_with::{DurationSeconds, serde_as};

use crate::names::{JobGroup, PoolName};
use crate::runners::count::RunnerCount;

/// # Plan Warning
///
/// A warning the plan reports to the user. The plan is still valid, but the
/// note says that it differs from what the formula or the fleet would have
/// given.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TypeGenerator)]
#[serde(tag = "note", rename_all = "kebab-case")]
pub enum PlanNote {
    /// The formula wanted more runners than the 256 jobs that GitHub's matrix
    /// allows.
    MatrixFull {
        /// The job group that was capped.
        group: JobGroup,
        /// The number of runners the formula wanted.
        wanted: RunnerCount,
        /// The group's total planned time, in whole seconds.
        #[serde_as(as = "DurationSeconds")]
        #[generator((0..3_600u64).map_gen(Duration::from_secs))]
        planned: Duration,
    },
    /// A class's shards wait on a fixed fleet that has no free runner.
    Queued {
        /// The fixed-fleet pool with no free runner.
        pool: PoolName,
        /// The job group whose shards queue.
        group: JobGroup,
    },
}

impl fmt::Display for PlanNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MatrixFull {
                group,
                wanted,
                planned,
            } => write!(
                f,
                "group `{group}` wants {} runners for {} planned seconds, over \
                 GitHub's 256-job matrix limit. Packed into 256 runners, \
                 balanced by planned seconds; set max for a lower cap",
                wanted.0,
                planned.as_secs(),
            ),
            Self::Queued { pool, group } => write!(
                f,
                "every eligible pool for group `{group}` is a full fixed \
                 fleet; its shards queue on `{pool}`",
            ),
        }
    }
}

#[cfg(test)]
mod plan_note_tests;

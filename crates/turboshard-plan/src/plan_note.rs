//! Notes: what the plan warns about without failing.

use std::fmt;
use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator};
use serde::Serialize;
use serde_with::{DurationSeconds, serde_as};

use crate::names::{JobGroup, PoolName};
use crate::runners::count::RunnerCount;

/// A warning the plan carries.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TypeGenerator)]
#[serde(tag = "note", rename_all = "kebab-case")]
pub enum PlanNote {
    /// The formula wanted more runners than GitHub's matrix holds.
    MatrixFull {
        /// The job group.
        group: JobGroup,
        /// What the formula wanted.
        wanted: RunnerCount,
        /// The group's planned seconds.
        #[serde_as(as = "DurationSeconds")]
        #[generator((0..3_600u64).map_gen(Duration::from_secs))]
        planned: Duration,
    },
    /// A class's shards wait on a fixed fleet with nothing free.
    Queued {
        /// The full pool.
        pool: PoolName,
        /// The job group.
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
mod tests;

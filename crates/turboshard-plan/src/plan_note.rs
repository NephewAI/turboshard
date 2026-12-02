//! Notes: what the plan warns about without failing.

use std::fmt;

use bolero_generator::TypeGenerator;
use serde::Serialize;

use crate::duration::DurationSeconds;
use crate::names::{JobGroup, PoolName};
use crate::runner_count::RunnerCount;

/// A warning the plan carries.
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
        planned: DurationSeconds,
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
                wanted.0, planned.0,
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

//! The [`PlanNote`] type, which holds warnings the plan carries without
//! failing.

use std::fmt;
use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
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
    /// A fixed fleet with no runner online was skipped for queueing.
    OfflineSkipped {
        /// The fixed-fleet pool with no runner online.
        pool: PoolName,
    },
    /// Every queueing fleet of a class has no runner online, so its shards
    /// queue on the best of them until a runner returns.
    OfflineQueued {
        /// The job group whose shards queue.
        group: JobGroup,
        /// The queueing pools of the class, all with no runner online.
        #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
        pools: Vec<PoolName>,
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
            Self::OfflineSkipped { pool } => write!(
                f,
                "fleet `{pool}` has no runner online; its shards queue \
                 elsewhere",
            ),
            Self::OfflineQueued { group, pools } => write!(
                f,
                "every queueing fleet for group `{group}` has no runner \
                 online ({}); its shards wait until one returns",
                PoolList(pools),
            ),
        }
    }
}

/// The pool names of a note, each in backticks and comma separated.
struct PoolList<'a>(&'a [PoolName]);

impl fmt::Display for PoolList<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let named: Vec<String> =
            self.0.iter().map(|pool| format!("`{pool}`")).collect();
        write!(f, "{}", named.join(", "))
    }
}

#[cfg(test)]
mod plan_note_tests;

//! Free-runner counts for a fixed fleet, computed from the answer of a GitHub
//! runner probe.

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{Label, PoolName};

/// # Free Runner Count
///
/// The number of idle runners in a fixed fleet that a run may claim.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct FreeRunners(#[generator(0..20u16)] pub u16);

/// # Runner Reserve
///
/// The number of runners a fixed fleet keeps unclaimed for other work. It is
/// the `reserve` key of a fixed-fleet pool.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct RunnerReserve(#[generator(0..5u16)] pub u16);

/// # Runner Connection
///
/// Whether a runner is connected to GitHub.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerConnection {
    /// The runner is connected.
    Online,
    /// The runner is not connected.
    Offline,
}

/// # Runner Job State
///
/// Whether a runner is running a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerJobState {
    /// The runner is running a job.
    Busy,
    /// The runner is free to take a job.
    Idle,
}

/// # Runner Status
///
/// One runner as GitHub's API reports it.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct RunnerState {
    /// Whether the runner is connected to GitHub.
    pub presence: RunnerConnection,
    /// Whether the runner is running a job.
    pub activity: RunnerJobState,
    /// The labels that the runner carries.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub labels: Vec<Label>,
}

/// # Fleet Probe Result
///
/// What GitHub returned when the binary probed a fixed fleet's runners.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum ProbeResult {
    /// The runners of the fleet that the probe listed.
    Runners(
        #[generator(produce::<Vec<_>>().with().len(0usize..=6))]
        Vec<RunnerState>,
    ),
    /// The probe call failed.
    Failed,
    /// The probe call ran out of time.
    TimedOut,
}

/// # Free Fleet
///
/// A fixed fleet and the number of its runners that are free to claim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FreeFleet {
    /// The fixed-fleet pool.
    pub pool: PoolName,
    /// The idle, online runners that carry every label, less the reserve.
    pub runners: FreeRunners,
}

impl FreeFleet {
    /// # Free Runner Counting
    ///
    /// Counts the idle, online runners that carry every label, less the
    /// reserve. A failed or timed-out probe yields none.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::{FreeFleet, FreeRunners, PoolName};
    /// use turboshard_plan::{ProbeResult, RunnerReserve};
    ///
    /// let trx = PoolName::from("trx");
    /// let probe = ProbeResult::TimedOut;
    /// let free = FreeFleet::count_free(&trx, probe, &[], RunnerReserve(1));
    /// assert_eq!(free.runners, FreeRunners(0));
    /// ```
    #[must_use]
    pub fn count_free(
        pool: &PoolName,
        probed: ProbeResult,
        labels: &[Label],
        reserve: RunnerReserve,
    ) -> Self {
        let idle = match probed {
            ProbeResult::Runners(runners) => runners
                .iter()
                .filter(|runner| runner.presence == RunnerConnection::Online)
                .filter(|runner| runner.activity == RunnerJobState::Idle)
                .filter(|runner| {
                    labels.iter().all(|label| runner.labels.contains(label))
                })
                .count(),
            ProbeResult::Failed | ProbeResult::TimedOut => 0,
        };
        let idle = u16::try_from(idle).unwrap_or(u16::MAX);
        Self {
            pool: pool.clone(),
            runners: FreeRunners(idle.saturating_sub(reserve.0)),
        }
    }
}

#[cfg(test)]
mod fleet_tests;

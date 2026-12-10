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
    /// The probe call failed or ran out of time.
    Unavailable,
}

/// # Queued Job
///
/// A job that another run of the workflow has queued and that no runner has
/// taken yet, as GitHub lists it.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct QueuedJob {
    /// The labels the job asks its runner for.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub labels: Vec<Label>,
}

/// # Fleet Queue
///
/// The queued jobs of other runs and the labels that tell which of them wait
/// for one fleet: those that ask for every one of the labels. With no labels,
/// none does.
#[derive(Debug, Clone, Copy)]
pub struct FleetQueue<'a> {
    /// The jobs that other unfinished runs of the workflow have queued.
    pub jobs: &'a [QueuedJob],
    /// The labels that a job asks for when it waits for this fleet.
    pub labels: &'a [Label],
}

impl FleetQueue<'_> {
    /// Counts the queued jobs that wait for the fleet.
    fn count_waiting(&self) -> usize {
        let waits = |job: &&QueuedJob| {
            !self.labels.is_empty()
                && self.labels.iter().all(|label| job.labels.contains(label))
        };
        self.jobs.iter().filter(waits).count()
    }
}

/// # Free Fleet
///
/// A fixed fleet and the number of its runners that are free to claim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FreeFleet {
    /// The fixed-fleet pool.
    pub pool: PoolName,
    /// The idle, online runners that carry every label, less the reserve and
    /// the jobs other runs have queued for the fleet.
    pub runners: FreeRunners,
}

impl FreeFleet {
    /// # Free Runner Counting
    ///
    /// Counts the idle, online runners that carry every label, less the
    /// reserve and less the queued jobs that wait for the fleet. An unavailable
    /// probe yields none.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::{FleetQueue, FreeFleet, FreeRunners, PoolName};
    /// use turboshard_plan::{ProbeResult, RunnerReserve};
    ///
    /// let trx = PoolName::from("trx");
    /// let probe = ProbeResult::Unavailable;
    /// let queue = FleetQueue { jobs: &[], labels: &[] };
    /// let reserve = RunnerReserve(1);
    /// let free = FreeFleet::count_free(&trx, probe, &[], reserve, queue);
    /// assert_eq!(free.runners, FreeRunners(0));
    /// ```
    #[must_use]
    pub fn count_free(
        pool: &PoolName,
        probed: ProbeResult,
        labels: &[Label],
        reserve: RunnerReserve,
        queue: FleetQueue<'_>,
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
            ProbeResult::Unavailable => 0,
        };
        let free = idle
            .saturating_sub(usize::from(reserve.0))
            .saturating_sub(queue.count_waiting());
        Self {
            pool: pool.clone(),
            runners: FreeRunners(u16::try_from(free).unwrap_or(u16::MAX)),
        }
    }
}

#[cfg(test)]
mod fleet_tests;

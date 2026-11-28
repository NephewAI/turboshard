//! Free runners of a fixed fleet, counted from a probe's answer.

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{Label, PoolName};

/// Idle runners of a fixed fleet.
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

/// Runners a fixed fleet keeps unclaimed.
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

/// Whether a runner is connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerConnection {
    /// Connected.
    Online,
    /// Not connected.
    Offline,
}

/// Whether a runner is running a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerJobState {
    /// Running a job.
    Busy,
    /// Free.
    Idle,
}

/// One runner as GitHub's API reports it.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct RunnerState {
    /// Connected or not.
    pub presence: RunnerConnection,
    /// Busy or not.
    pub activity: RunnerJobState,
    /// The labels it carries.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub labels: Vec<Label>,
}

/// What a fleet probe came back with.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum ProbeResult {
    /// The fleet's runners.
    Runners(
        #[generator(produce::<Vec<_>>().with().len(0usize..=6))]
        Vec<RunnerState>,
    ),
    /// The call failed.
    Failed,
    /// The call ran out of time.
    TimedOut,
}

/// A fixed fleet and how many of its runners are free.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FreeFleet {
    /// The pool.
    pub pool: PoolName,
    /// Idle online runners with every label, less the reserve.
    pub runners: FreeRunners,
}

impl FreeFleet {
    /// Idle runners with every label, less the reserve; none if probing failed.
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
mod tests;

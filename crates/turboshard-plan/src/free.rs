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
pub struct Reserve(#[generator(0..5u16)] pub u16);

/// Whether a runner is connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Connection {
    /// Connected.
    Online,
    /// Not connected.
    Offline,
}

/// Whether a runner is running a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Activity {
    /// Running a job.
    Busy,
    /// Free.
    Idle,
}

/// One runner as GitHub's API reports it.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct RunnerState {
    /// Connected or not.
    pub presence: Connection,
    /// Busy or not.
    pub activity: Activity,
    /// The labels it carries.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub labels: Vec<Label>,
}

/// What a fleet probe came back with.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum Probed {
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
pub struct Free {
    /// The pool.
    pub pool: PoolName,
    /// Idle online runners with every label, less the reserve.
    pub runners: FreeRunners,
}

impl Free {
    /// Idle runners with every label, less the reserve; none if probing failed.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::{Free, FreeRunners, PoolName, Probed, Reserve};
    ///
    /// let trx = PoolName::from("trx");
    /// let free = Free::count(&trx, Probed::TimedOut, &[], Reserve(1));
    /// assert_eq!(free.runners, FreeRunners(0));
    /// ```
    #[must_use]
    pub fn count(
        pool: &PoolName,
        probed: Probed,
        labels: &[Label],
        reserve: Reserve,
    ) -> Self {
        let idle = match probed {
            Probed::Runners(runners) => runners
                .iter()
                .filter(|runner| runner.presence == Connection::Online)
                .filter(|runner| runner.activity == Activity::Idle)
                .filter(|runner| {
                    labels.iter().all(|label| runner.labels.contains(label))
                })
                .count(),
            Probed::Failed | Probed::TimedOut => 0,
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

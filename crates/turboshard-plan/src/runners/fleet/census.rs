//! The census of a fixed fleet: the inputs of its free count, as the log
//! prints them.

use std::fmt;

use super::{
    FleetQueue, FreeRunners, ProbeResult, RunnerConnection, RunnerJobState,
    RunnerReserve, RunnerState,
};
use crate::names::Label;

/// # Fleet Census
///
/// How a fixed fleet's free count came about: the runners GitHub listed, the
/// queued jobs that wait for the fleet and the reserve. It prints as the
/// inputs and the result, such as
/// `4 online, 3 busy, 1 idle, 1 queued, reserve 0 → 0 free`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FleetCensus {
    /// How many runners the probe listed, whatever their labels or state, or
    /// `None` when the probe gave no list.
    listed: Option<usize>,
    /// How many listed runners are online and carry every label.
    pub(super) online: usize,
    /// How many of those are running a job.
    pub(super) busy: usize,
    /// How many of those are free to take a job.
    pub(super) idle: usize,
    /// How many queued jobs of other runs wait for the fleet.
    queued: usize,
    /// The runners that the fleet keeps unclaimed.
    reserve: RunnerReserve,
    /// The runners left to claim.
    pub(super) free: FreeRunners,
}

impl FleetCensus {
    /// Counts the runners that carry every label, the queued jobs and the
    /// reserve of one fleet.
    pub(super) fn count(
        probed: &ProbeResult,
        labels: &[Label],
        reserve: RunnerReserve,
        queue: FleetQueue<'_>,
    ) -> Self {
        let (listed, runners) = match probed {
            ProbeResult::Runners(runners) => {
                (Some(runners.len()), runners.as_slice())
            }
            ProbeResult::Unavailable => (None, &[][..]),
        };
        let online = |runner: &&RunnerState| {
            runner.presence == RunnerConnection::Online
                && labels.iter().all(|label| runner.labels.contains(label))
        };
        let online_count = runners.iter().filter(online).count();
        let idle = runners
            .iter()
            .filter(online)
            .filter(|runner| runner.activity == RunnerJobState::Idle)
            .count();
        let queued = queue.count_waiting();
        let free = idle
            .saturating_sub(usize::from(reserve.0))
            .saturating_sub(queued);
        Self {
            listed,
            online: online_count,
            busy: online_count.saturating_sub(idle),
            idle,
            queued,
            reserve,
            free: FreeRunners(u16::try_from(free).unwrap_or(u16::MAX)),
        }
    }
}

impl FleetCensus {
    /// Returns whether the probe listed runners but none is online, so the
    /// fleet's box is down rather than full.
    pub(super) fn is_offline(&self) -> bool {
        self.listed.is_some_and(|listed| listed > 0) && self.online == 0
    }
}

impl fmt::Display for FleetCensus {
    /// Prints the inputs of the free count and the count, and says when the
    /// probe gave no runner list or an empty one.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let runners = match self.listed {
            None => "no runner list".to_owned(),
            Some(0) => "0 runners visible: check the token's scope".to_owned(),
            Some(_) => format!(
                "{} online, {} busy, {} idle, {} queued",
                self.online, self.busy, self.idle, self.queued
            ),
        };
        write!(
            f,
            "{runners}, reserve {} → {} free",
            self.reserve.0, self.free.0
        )
    }
}

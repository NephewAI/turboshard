//! The census of a fixed fleet: its runners and queue, the free count they
//! give, and how long a new job would wait there.

use std::fmt;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};

use super::{
    FleetQueue, FreeRunners, ProbeResult, RunnerConnection, RunnerJobState,
    RunnerReserve, RunnerState,
};
use crate::names::Label;

/// # Fleet Census
///
/// What a plan knows of one fixed fleet: the runners GitHub listed, the queued
/// jobs that wait for the fleet, the reserve, and the free count they give. It
/// prints as the inputs and the result, such as
/// `4 online, 3 busy, 1 idle, 1 queued, reserve 0 → 0 free`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, TypeGenerator)]
pub struct FleetCensus {
    /// How many runners the probe listed, whatever their labels or state, or
    /// `None` when the probe gave no list.
    #[generator(produce::<Option<u8>>().map_gen(|n| n.map(usize::from)))]
    pub(crate) listed: Option<usize>,
    /// How many listed runners are online and carry every label.
    #[generator(0..20usize)]
    pub(crate) online: usize,
    /// How many of those are running a job.
    #[generator(0..20usize)]
    pub(crate) busy: usize,
    /// How many of those are free to take a job.
    #[generator(0..20usize)]
    pub(crate) idle: usize,
    /// How many queued jobs of other runs wait for the fleet, or `None` when
    /// the queue is unknown.
    #[generator(produce::<Option<u8>>().map_gen(|n| n.map(usize::from)))]
    pub(crate) queued: Option<usize>,
    /// The runners that the fleet keeps unclaimed.
    pub(crate) reserve: RunnerReserve,
    /// The runners left to claim.
    pub(crate) free: FreeRunners,
}

impl FleetCensus {
    /// # Free Runner Counting
    ///
    /// Counts the idle, online runners that carry every label, less the
    /// reserve and less the queued jobs that wait for the fleet. An unavailable
    /// probe or an unknown queue leaves none free.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::{FleetCensus, FleetQueue, ProbeResult};
    /// use turboshard_plan::RunnerReserve;
    ///
    /// let probe = ProbeResult::Unavailable;
    /// let queue = FleetQueue { jobs: Some(&[]), labels: &[] };
    /// let reserve = RunnerReserve(1);
    /// let census = FleetCensus::count_free(&probe, &[], reserve, queue);
    /// assert_eq!(census.to_string(), "no runner list, reserve 1 → 0 free");
    /// ```
    #[must_use]
    pub fn count_free(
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
        let free = queued.map_or(0, |queued| {
            idle.saturating_sub(usize::from(reserve.0))
                .saturating_sub(queued)
        });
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

    /// Returns whether the probe listed runners but none is online, so the
    /// fleet's box is down rather than full.
    pub(crate) fn is_offline(&self) -> bool {
        self.listed.is_some_and(|listed| listed > 0) && self.online == 0
    }

    /// Estimates how long a job waits that joins the fleet's queue behind
    /// `ahead` jobs of this run, in the time one job takes. An offline fleet's
    /// wait never ends, an unknown queue counts as empty and a fleet with no
    /// runner list as one runner.
    pub(crate) fn estimate_wait(&self, ahead: usize) -> f64 {
        let jobs = self.queued.unwrap_or(0).saturating_add(ahead);
        let convert =
            |n: usize| f64::from(u32::try_from(n).unwrap_or(u32::MAX));
        if self.is_offline() {
            f64::INFINITY
        } else {
            convert(jobs.saturating_add(1)) / convert(self.online.max(1))
        }
    }
}

impl fmt::Display for FleetCensus {
    /// Prints the inputs of the free count and the count, and says when the
    /// probe gave no runner list or an empty one.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let queued = self
            .queued
            .map_or_else(|| "unknown".to_owned(), |queued| queued.to_string());
        let runners = match self.listed {
            None => "no runner list".to_owned(),
            Some(0) => "0 runners visible: check the token's scope".to_owned(),
            Some(_) => format!(
                "{} online, {} busy, {} idle, {queued} queued",
                self.online, self.busy, self.idle
            ),
        };
        write!(
            f,
            "{runners}, reserve {} → {} free",
            self.reserve.0, self.free.0
        )
    }
}

//! The survey of the fixed fleets of a profile: each fleet's runners together
//! with the jobs that other runs of the workflow have queued.

use std::collections::BTreeMap;
use std::time::Duration;

use futures::future::join;
use jiff::{SignedDuration, Timestamp};
use tokio::time::timeout;
use turboshard_config::FleetProbe;
use turboshard_plan::{FleetQueue, FreeFleet, FreeRunners, PoolName};
use turboshard_plan::{ProbeResult, QueuedJob, RunId};

use super::hub::WorkflowHub;
use crate::github::fleet::RunnerFleet;

/// The longest time one fleet probe may take before it counts as failed.
const PROBE: Duration = Duration::from_millis(800);

/// The longest time the read of the queued jobs may take before the queue
/// counts as unknown.
const QUEUE: Duration = Duration::from_secs(3);

/// How far back the unfinished runs whose queued jobs count were created.
const QUEUE_WINDOW: SignedDuration = SignedDuration::from_mins(15);

/// # Fleet Survey
///
/// What GitHub said about the fixed fleets of a profile: each fleet's runners
/// and the jobs that other runs have queued. When the queue is unknown, every
/// fleet counts as full.
#[derive(Default)]
pub(super) struct FleetSurvey {
    /// The probe result of each fleet's pool. It is empty when the queue is
    /// unknown.
    answers: BTreeMap<PoolName, ProbeResult>,
    /// The jobs that other unfinished runs have queued, or `None` when they
    /// cannot be known.
    queued: Option<Vec<QueuedJob>>,
}

impl FleetSurvey {
    /// Probes every fleet and reads the queued jobs at the same time.
    pub(super) async fn ask_github(
        fleets: impl IntoIterator<Item = (PoolName, RunnerFleet)> + Send,
        probes: &[FleetProbe<'_>],
        run: RunId,
        hub: &WorkflowHub,
    ) -> Self {
        let (answers, queued) = join(
            hub.client.probe_fleets(fleets, PROBE),
            read_queued_jobs(hub, run, probes),
        )
        .await;
        Self {
            answers: answers.into_iter().filter(|_| queued.is_some()).collect(),
            queued,
        }
    }

    /// Counts each fleet's free runners from the survey.
    pub(super) fn count_free(
        mut self,
        probes: &[FleetProbe<'_>],
    ) -> BTreeMap<PoolName, FreeRunners> {
        let jobs = self.queued.as_deref().unwrap_or_default();
        probes
            .iter()
            .map(|each| {
                let queue = FleetQueue {
                    jobs,
                    labels: &each.capacity.queue_labels(),
                };
                let result = self
                    .answers
                    .remove(each.pool)
                    .unwrap_or(ProbeResult::Unavailable);
                let free = FreeFleet::count_free(
                    each.pool,
                    result,
                    &each.capacity.labels,
                    each.capacity.reserve,
                    queue,
                );
                (free.pool, free.runners)
            })
            .collect()
    }
}

/// Lists the jobs that other unfinished runs of the workflow have queued, or
/// `None` when they cannot be read in time. With no fixed fleet to count, none
/// are read.
async fn read_queued_jobs(
    hub: &WorkflowHub,
    run: RunId,
    probes: &[FleetProbe<'_>],
) -> Option<Vec<QueuedJob>> {
    if probes.is_empty() {
        return Some(Vec::new());
    }
    let since = Timestamp::now().checked_sub(QUEUE_WINDOW).ok()?;
    let read = hub.client.queued_jobs(&hub.workflow, since, run);
    timeout(QUEUE, read)
        .await
        .map_err(|_| tracing::warn!("the queued jobs ran out of time"))
        .ok()?
        .inspect_err(|error| {
            tracing::warn!(
                %error,
                "couldn't read the queued jobs, so no fleet has a free runner"
            );
        })
        .ok()
}

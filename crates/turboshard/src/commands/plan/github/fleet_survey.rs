//! The survey of the fixed fleets of a profile: each fleet's runners together
//! with the jobs that other runs of the workflow have queued.

use std::collections::BTreeMap;
use std::future::Future;

use futures::future::join;
use jiff::{SignedDuration, Timestamp};
use turboshard_config::FleetProbe;
use turboshard_plan::{FleetQueue, FreeFleet, FreeRunners, PoolName};
use turboshard_plan::{ProbeResult, QueuedJob, RunId};

use super::fleet_identity::{FleetId, TokenSource};
use super::hub::WorkflowHub;
use crate::commands::plan::phase_timer::PhaseTimer;
use crate::github::fleet::RunnerFleet;
use crate::logging::PHASE_TARGET;

/// How far back the unfinished runs whose queued jobs count were created.
const QUEUE_WINDOW: SignedDuration = SignedDuration::from_mins(15);

/// What one fleet's probe answered and where its token came from.
struct FleetAnswer {
    /// The runners the probe listed, or that the probe failed.
    result: ProbeResult,
    /// Where the probe's token came from.
    token: TokenSource,
}

impl FleetAnswer {
    /// Logs one info line with the inputs of the fleet's free count, at every
    /// log level.
    fn log_count(&self, free: &FreeFleet) {
        tracing::info!(
            target: PHASE_TARGET,
            "fleet {}: {} ({})",
            free.pool,
            free.census,
            self.token
        );
    }
}

/// # Fleet Survey
///
/// What GitHub said about the fixed fleets of a profile: each fleet's runners
/// and the jobs that other runs have queued. When the queue is unknown, every
/// fleet counts as full.
#[derive(Default)]
pub(super) struct FleetSurvey {
    /// What each fleet's probe answered. It is empty without a GitHub hub.
    answers: BTreeMap<PoolName, FleetAnswer>,
    /// The jobs that other unfinished runs have queued, or `None` when they
    /// cannot be known.
    queued: Option<Vec<QueuedJob>>,
}

impl FleetSurvey {
    /// Probes every fleet and reads the queued jobs at the same time.
    pub(super) async fn ask_github(
        fleets: impl Future<Output = Vec<(FleetId, RunnerFleet)>> + Send,
        probes: &[FleetProbe<'_>],
        run: RunId,
        hub: &WorkflowHub,
    ) -> Self {
        let probing = async {
            let fleets = fleets.await;
            let timer = PhaseTimer::new();
            let answers = hub.client.probe_fleets(fleets).await;
            timer.log_phase(format_args!("probed {} fleets", answers.len()));
            answers
        };
        let (answers, queued) =
            join(probing, read_queued_jobs(hub, run, probes)).await;
        Self {
            answers: answers
                .into_iter()
                .map(|(fleet, result)| {
                    let token = fleet.token;
                    (fleet.pool, FleetAnswer { result, token })
                })
                .collect(),
            queued,
        }
    }

    /// Counts each fleet's free runners from the survey.
    pub(super) fn count_free(
        mut self,
        probes: &[FleetProbe<'_>],
    ) -> BTreeMap<PoolName, FreeRunners> {
        let jobs = self.queued.as_deref().unwrap_or_default();
        let unavailable = ProbeResult::Unavailable;
        probes
            .iter()
            .map(|each| {
                let queue = FleetQueue {
                    jobs,
                    labels: &each.capacity.queue_labels(),
                };
                let answer = self.answers.remove(each.pool);
                let result = answer
                    .as_ref()
                    .map(|answer| &answer.result)
                    .filter(|_| self.queued.is_some())
                    .unwrap_or(&unavailable);
                let free = FreeFleet::count_free(
                    each.pool,
                    result,
                    &each.capacity.labels,
                    each.capacity.reserve,
                    queue,
                );
                if let Some(answer) = &answer {
                    answer.log_count(&free);
                }
                (free.pool, free.runners)
            })
            .collect()
    }
}

/// Lists the jobs that other unfinished runs of the workflow have queued, or
/// `None` when they cannot be read. With no fixed fleet to count, none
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
    PhaseTimer::time_future("read the queued jobs", read)
        .await
        .inspect_err(|error| {
            tracing::warn!(
                %error,
                "couldn't read the queued jobs, so no fleet has a free runner"
            );
        })
        .ok()
}

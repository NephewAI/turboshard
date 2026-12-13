//! The read of the plan that the run to defer to stored.

use turboshard_plan::OtherPlan;

use super::hub::WorkflowHub;
use crate::commands::StoredPlan;
use crate::commands::plan::hooks::{DeferTarget, PlanHooks};
use crate::commands::plan::phase_timer::PhaseTimer;
use turboshard_turbo::RemoteCache;

/// Reads the tasks and hashes that the run to defer to planned, when the
/// `defer-to` input or a plan hook names one and both a GitHub hub and a cache
/// are available.
#[tracing::instrument(level = "debug", skip_all)]
pub(super) async fn find_deferred(
    hub: Option<&WorkflowHub>,
    cache: Option<&RemoteCache>,
    hooks: &PlanHooks,
) -> Option<OtherPlan> {
    let target = hooks.read_answer().await.ok()?.defer_to;
    let run = target.run()?;
    let Some((hub, cache)) = hub.zip(cache) else {
        tracing::warn!("defer-to needs GitHub and the cache; nothing deferred");
        return None;
    };
    let reading = async {
        let polls = !hub.defer_wait.is_zero();
        if polls && matches!(target, DeferTarget::Hook(_)) {
            hub.wait_for_plan_of(run, cache).await
        } else {
            hub.plan_of(run, cache).await
        }
    };
    let read = PhaseTimer::time_future("read the plan to defer to", reading);
    let StoredPlan { tasks, .. } = read.await?;
    let runs = tasks
        .into_iter()
        .filter_map(|task| Some((task.id, task.hash?)))
        .collect();
    Some(OtherPlan { runs })
}

//! Reshapes generated requests so that the property tests can rely on them.

use crate::request::cache::CacheState;
use crate::request::plan::PlanRequest;
use crate::runners::capabilities::CapabilityKind;
use crate::runners::pool::FleetKind;
use crate::shards::plan::ShardPlan;
use crate::tasks::tag::TaskTag;

impl PlanRequest {
    /// Returns a repaired request that always plans.
    pub(in super::super) fn into_plannable(self) -> Self {
        let mut request = self.into_repaired();
        let capabilities = request.capabilities.clone();
        let keep = |tag: &TaskTag| match tag {
            TaskTag::Needs(name) => {
                capabilities.capability_kind(name) != Some(CapabilityKind::Host)
            }
            TaskTag::Pool(_) => false,
            TaskTag::Env(_) | TaskTag::Other(_) => true,
        };
        request.tasks = request.tasks.clone().map_tasks(|_, mut task| {
            task.tags.retain(keep);
            task.package_tags.retain(keep);
            task
        });
        request.pools.iter_mut().for_each(|pool| {
            pool.refuses.clear();
            pool.fleet = FleetKind::Unlimited;
        });
        request.max = None;
        request
    }

    /// Returns the request whose cache answers each hashed task from `answers`,
    /// in turn.
    pub(in super::super) fn with_cache_answers(
        &self,
        answers: &[CacheState],
    ) -> Self {
        let hashes =
            self.tasks.iter().filter_map(|(_, task)| task.hash.clone());
        Self {
            cache: hashes.zip(answers.iter().cycle().copied()).collect(),
            ..self.clone()
        }
    }

    /// Returns the plannable request, which explains every task, together with
    /// its plan.
    pub(in super::super) fn explain_every_task(
        &self,
    ) -> Option<(Self, ShardPlan)> {
        let plannable = self.clone().into_plannable();
        let request = Self {
            explain: plannable.tasks.iter().map(|(id, _)| id.clone()).collect(),
            ..plannable
        };
        let plan = request.plan_shards().ok()?;
        Some((request, plan))
    }
}

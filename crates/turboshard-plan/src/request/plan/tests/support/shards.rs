//! Helpers that solve a request and compute what its shards should render.

use std::collections::BTreeMap;

use crate::names::{EnvVar, Rendered};
use crate::request::overlay::EnvOverlay;
use crate::request::plan::PlanRequest;
use crate::runners::pool::RunnerPool;
use crate::shards::context::TemplateContext;
use crate::shards::plan::{PlannedTask, ShardPlan};
use crate::shards::runner::RunnerShard;
use crate::tasks::input::{TaskKey, TurboTask};
use crate::tasks::tag::TaskTag;

impl PlanRequest {
    /// Returns the repaired request and its plan, when it plans.
    pub(in super::super) fn solve_repaired(&self) -> Option<(Self, ShardPlan)> {
        let repaired = self.clone().into_repaired();
        let plan = repaired.plan_shards().ok()?;
        Some((repaired, plan))
    }

    /// Returns the pool that a shard runs on.
    pub(in super::super) fn pool_of(
        &self,
        shard: &RunnerShard,
    ) -> Option<&RunnerPool> {
        self.pools.get(shard.pool)
    }

    /// Returns the template context for a shard.
    pub(in super::super) fn context_of<'a>(
        &'a self,
        shard: &'a RunnerShard,
    ) -> Option<TemplateContext<'a>> {
        let pool = self.pool_of(shard)?;
        Some(TemplateContext {
            run: &self.run,
            vars: &self.vars,
            group: &shard.entry.group,
            pool: &pool.name,
            index: shard.entry.index,
            profile: &pool.shard,
            needs: &shard.needs,
            has: &pool.has,
        })
    }

    /// Returns the environment that a task's overlays give it in a shard, from
    /// the config.
    pub(in super::super) fn expected_env(
        &self,
        id: &TaskKey,
        ctx: &TemplateContext<'_>,
    ) -> BTreeMap<EnvVar, Rendered> {
        let tags = self
            .tasks
            .find_task(id)
            .into_iter()
            .flat_map(TurboTask::all_tags);
        let overlays = tags.filter_map(|tag| match tag {
            TaskTag::Env(name) => self.overlays.get(name),
            _ => None,
        });
        let applying = overlays
            .filter(|overlay| !overlay.except.contains(id))
            .filter(|overlay| overlay.overlay_applies(ctx));
        applying
            .flat_map(|overlay| overlay.set.iter())
            .filter_map(|(var, template)| {
                Some((var.clone(), template.render_shard(ctx).ok()?))
            })
            .collect()
    }
}

impl EnvOverlay {
    /// Returns whether the overlay's `when` lets it apply in this context.
    fn overlay_applies(&self, ctx: &TemplateContext<'_>) -> bool {
        self.when.as_ref().is_none_or(|when| {
            when.render_shard(ctx).is_ok_and(|text| text.is_truthy())
        })
    }
}

impl ShardPlan {
    /// Returns the planned tasks of one shard.
    pub(in super::super) fn tasks_of<'a>(
        &'a self,
        shard: &'a RunnerShard,
    ) -> impl Iterator<Item = &'a PlannedTask> {
        self.tasks
            .iter()
            .filter(|task| shard.planned.contains(&task.id))
    }
}

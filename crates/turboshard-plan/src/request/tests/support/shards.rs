//! A solved request, and what its shards should render.

use std::collections::BTreeMap;

use crate::context::TemplateContext;
use crate::names::{EnvVar, Rendered};
use crate::overlay::Overlay;
use crate::plan::{Plan, PlannedTask};
use crate::pool::Pool;
use crate::request::PlanRequest;
use crate::shard::Shard;
use crate::tag::Tag;
use crate::task::{Task, TaskKey};
use crate::template::Condition;

impl PlanRequest {
    /// The repaired request and its plan, when it plans.
    pub(in super::super) fn solved(&self) -> Option<(Self, Plan)> {
        let repaired = self.clone().repaired();
        let plan = repaired.plan().ok()?;
        Some((repaired, plan))
    }

    /// The pool a shard runs on.
    pub(in super::super) fn pool_of(&self, shard: &Shard) -> Option<&Pool> {
        self.pools.get(shard.pool.0)
    }

    /// The templates' context for a shard.
    pub(in super::super) fn context_of<'a>(
        &'a self,
        shard: &'a Shard,
    ) -> Option<TemplateContext<'a>> {
        let pool = self.pool_of(shard)?;
        Some(TemplateContext {
            run: &self.run,
            vars: &self.vars,
            group: &shard.entry.group,
            pool: &pool.name,
            index: shard.entry.index,
            profile: &pool.shard,
        })
    }

    /// The environment a task's overlays give it in a shard, from the config.
    pub(in super::super) fn expected_env(
        &self,
        id: &TaskKey,
        ctx: &TemplateContext<'_>,
    ) -> BTreeMap<EnvVar, Rendered> {
        let mut env = BTreeMap::new();
        let tags = self.tasks.get(id).into_iter().flat_map(Task::all_tags);
        let overlays = tags.filter_map(|tag| match tag {
            Tag::Env(name) => self.overlays.get(name),
            _ => None,
        });
        for overlay in overlays.filter(|overlay| !overlay.except.contains(id)) {
            if overlay.applies(ctx) {
                let set = overlay.set.iter();
                env.extend(set.filter_map(|(var, template)| {
                    Some((var.clone(), template.render(ctx).ok()?))
                }));
            }
        }
        env
    }
}

impl Overlay {
    /// Whether the overlay's `when` lets it apply in this context.
    fn applies(&self, ctx: &TemplateContext<'_>) -> bool {
        self.when.as_ref().is_none_or(|when| {
            when.render(ctx)
                .is_ok_and(|text| text.condition() == Condition::Applies)
        })
    }
}

impl Plan {
    /// The planned tasks of one shard.
    pub(in super::super) fn tasks_of<'a>(
        &'a self,
        shard: &'a Shard,
    ) -> impl Iterator<Item = &'a PlannedTask> {
        self.tasks
            .iter()
            .filter(|task| shard.planned.contains(&task.id))
    }
}

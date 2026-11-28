//! Requests reshaped so that the properties can rely on them.

use crate::cache::CacheState;
use crate::capability::CapabilityKind;
use crate::graph::TaskGraph;
use crate::plan::ShardPlan;
use crate::pool::FleetKind;
use crate::request::PlanRequest;
use crate::tag::TaskTag;
use crate::task::{ScriptPresence, TaskKey};
use std::collections::BTreeSet;

impl PlanRequest {
    /// A repaired request that always plans.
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
        request.tasks.values_mut().for_each(|task| {
            task.tags.retain(keep);
            task.package_tags.retain(keep);
        });
        request.pools.iter_mut().for_each(|pool| {
            pool.refuses.clear();
            pool.fleet = FleetKind::Unlimited;
        });
        request.max = None;
        request
    }

    /// The request whose cache answers each hashed task by `answers`, in turn.
    pub(in super::super) fn with_cache_answers(
        &self,
        answers: &[CacheState],
    ) -> Self {
        let hashes = self.tasks.values().filter_map(|task| task.hash.clone());
        Self {
            cache: hashes.zip(answers.iter().cycle().copied()).collect(),
            ..self.clone()
        }
    }

    /// The plannable request, explaining every task, and its plan.
    pub(in super::super) fn explain_every_task(
        &self,
    ) -> Option<(Self, ShardPlan)> {
        let plannable = self.clone().into_plannable();
        let request = Self {
            explain: plannable.tasks.keys().cloned().collect(),
            ..plannable
        };
        let plan = request.plan_shards().ok()?;
        Some((request, plan))
    }

    /// The scripted tasks a shard runs for a planned task: it and its misses.
    pub(in super::super) fn runs_of(&self, id: &TaskKey) -> BTreeSet<TaskKey> {
        let graph = TaskGraph::build_graph(self);
        let at = self.tasks.keys().position(|key| key == id);
        let reached =
            at.into_iter().flat_map(|at| graph.missed_prerequisites(at));
        let nodes = reached.filter_map(|at| graph.node_at(*at));
        let scripted =
            nodes.filter(|node| node.task.script == ScriptPresence::Present);
        scripted
            .map(|node| node.id.clone())
            .chain(std::iter::once(id.clone()))
            .collect()
    }
}

//! Requests reshaped so that the properties can rely on them.

use crate::cache::CacheState;
use crate::capability::CapabilityKind;
use crate::graph::Graph;
use crate::plan::Plan;
use crate::pool::Fleet;
use crate::request::PlanRequest;
use crate::tag::Tag;
use crate::task::{Script, TaskKey};
use std::collections::BTreeSet;

impl PlanRequest {
    /// A repaired request that always plans.
    pub(in super::super) fn plannable(self) -> Self {
        let mut request = self.repaired();
        let capabilities = request.capabilities.clone();
        let keep = |tag: &Tag| match tag {
            Tag::Needs(name) => {
                capabilities.kind(name) != Some(CapabilityKind::Host)
            }
            Tag::Pool(_) => false,
            Tag::Env(_) | Tag::Other(_) => true,
        };
        for task in request.tasks.values_mut() {
            task.tags.retain(keep);
            task.package_tags.retain(keep);
        }
        for pool in &mut request.pools {
            pool.refuses.clear();
            pool.fleet = Fleet::Unlimited;
        }
        request.max = None;
        request
    }

    /// The request whose cache answers each hashed task by `answers`, in turn.
    pub(in super::super) fn answered(&self, answers: &[CacheState]) -> Self {
        let hashes = self.tasks.values().filter_map(|task| task.hash.clone());
        let mut request = self.clone();
        request.cache = hashes.zip(answers.iter().cycle().copied()).collect();
        request
    }

    /// The plannable request, explaining every task, and its plan.
    pub(in super::super) fn explained(&self) -> Option<(Self, Plan)> {
        let mut request = self.clone().plannable();
        request.explain = request.tasks.keys().cloned().collect();
        let plan = request.plan().ok()?;
        Some((request, plan))
    }

    /// The scripted tasks a shard runs for a planned task: it and its misses.
    pub(in super::super) fn runs_of(&self, id: &TaskKey) -> BTreeSet<TaskKey> {
        let graph = Graph::build(self);
        let at = self.tasks.keys().position(|key| key == id);
        let reached =
            at.into_iter().flat_map(|at| graph.missed_prerequisites(at));
        let nodes = reached.filter_map(|at| graph.node(*at));
        let scripted = nodes.filter(|node| node.task.script == Script::Present);
        let mut runs: BTreeSet<TaskKey> =
            scripted.map(|node| node.id.clone()).collect();
        runs.insert(id.clone());
        runs
    }
}

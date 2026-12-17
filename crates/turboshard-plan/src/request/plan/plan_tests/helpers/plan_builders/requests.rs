//! Helpers that read and reshape generated requests for the property tests.

use std::collections::BTreeSet;

use crate::names::{CapName, PoolName};
use crate::request::cache::{CacheForce, CacheState};
use crate::request::plan::PlanRequest;
use crate::runners::capabilities::CapabilityKind;
use crate::runners::pool::FleetKind;
use crate::shards::plan::ShardPlan;
use crate::tasks::input::{
    CachePolicy, ListingStatus, ScriptPresence, TaskKey, TurboTask,
};
use crate::tasks::tag::TaskTag;

impl PlanRequest {
    /// Returns the tasks that planning reaches, which are the listed and
    /// scripted ones and those found through scriptless ones.
    pub(crate) fn planned_ids(&self) -> BTreeSet<TaskKey> {
        let mut stack: Vec<&TaskKey> = self
            .tasks
            .iter()
            .filter(|(_, task)| task.listing == ListingStatus::Listed)
            .map(|(id, _)| id)
            .collect();
        let mut seen = BTreeSet::new();
        let mut planned = BTreeSet::new();
        while let Some(id) = stack.pop() {
            let Some(task) = self.tasks.find_task(id) else {
                continue;
            };
            if !seen.insert(id) {
                continue;
            }
            match task.script {
                ScriptPresence::Present => {
                    planned.insert(id.clone());
                }
                ScriptPresence::Absent => {
                    stack.extend(self.dependency_ids(task));
                }
            }
        }
        planned
    }

    /// Returns the capabilities that a task needs by the tags of its missed
    /// prerequisites.
    pub(crate) fn tagged_needs(&self, id: &TaskKey) -> BTreeSet<CapName> {
        let tags = self.waited_tags(id);
        let needs = tags.filter_map(|tag| match tag {
            TaskTag::Needs(name) => Some(name.clone()),
            _ => None,
        });
        needs.collect()
    }

    /// Returns the tags of a task and of every missed prerequisite.
    fn waited_tags<'a>(
        &'a self,
        id: &'a TaskKey,
    ) -> impl Iterator<Item = &'a TaskTag> {
        let waited = self.waited_ids(id).into_iter();
        let tasks = waited.filter_map(|id| self.tasks.find_task(id));
        tasks.flat_map(TurboTask::all_tags)
    }

    /// Returns the pins that the tags of a task and its missed prerequisites
    /// name.
    pub(crate) fn pins_of<'a>(&'a self, id: &'a TaskKey) -> Vec<&'a PoolName> {
        let pins = self.waited_tags(id).filter_map(|tag| match tag {
            TaskTag::Pool(name) => Some(name),
            _ => None,
        });
        pins.collect()
    }
}

impl PlanRequest {
    /// Returns whether a task has to run, which holds when it misses the cache
    /// or when all tasks do.
    pub(crate) fn is_missed(&self, id: &TaskKey) -> bool {
        let Some(task) = self.tasks.find_task(id) else {
            return false;
        };
        let answer = task.hash.as_ref().and_then(|hash| self.cache.get(hash));
        let hit = task.cacheable == CachePolicy::Cached
            && answer == Some(&CacheState::Hit);
        self.force == CacheForce::On || !hit
    }

    /// Returns whether a task has a script.
    pub(crate) fn is_scripted(&self, id: &TaskKey) -> bool {
        let script = self.tasks.find_task(id).map(|task| task.script);
        script == Some(ScriptPresence::Present)
    }

    /// Returns whether a task has a script and has to run.
    pub(crate) fn is_missed_script(&self, id: &TaskKey) -> bool {
        self.is_scripted(id) && self.is_missed(id)
    }

    /// Returns the scripted dependencies of a task that have to run.
    pub(crate) fn missed_scripts_of(&self, id: &TaskKey) -> BTreeSet<&TaskKey> {
        let own = self.tasks.find_task(id).into_iter();
        let deps = own.flat_map(|task| self.dependency_ids(task));
        deps.filter(|dep| self.is_missed_script(dep)).collect()
    }

    /// Returns the task and every task that it waits for through missed
    /// prerequisites.
    pub(crate) fn waited_ids<'a>(
        &'a self,
        id: &'a TaskKey,
    ) -> BTreeSet<&'a TaskKey> {
        let mut stack = vec![id];
        let mut seen = BTreeSet::new();
        while let Some(at) = stack.pop() {
            let deps = self.tasks.find_task(at).into_iter();
            let deps = deps.flat_map(|task| self.dependency_ids(task));
            let fresh = seen.insert(at);
            stack.extend(deps.filter(|dep| fresh && self.is_missed(dep)));
        }
        seen
    }

    /// Returns the ids of the dependencies of a task that the request holds.
    pub(crate) fn dependency_ids(&self, task: &TurboTask) -> Vec<&TaskKey> {
        let keys = task.deps.iter().map(|dep| self.tasks.get(dep.0));
        keys.flatten().map(|(id, _)| id).collect()
    }
}

impl PlanRequest {
    /// Returns a repaired request that always plans.
    pub(crate) fn into_plannable(self) -> Self {
        let mut request = self.into_repaired();
        let capabilities = request.capabilities.clone();
        let keep = |tag: &TaskTag| match tag {
            TaskTag::Needs(name) => {
                capabilities.capability_kind(name) != Some(CapabilityKind::Host)
            }
            TaskTag::Pool(_) | TaskTag::Before(_) => false,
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
    pub(crate) fn with_cache_answers(&self, answers: &[CacheState]) -> Self {
        let hashes =
            self.tasks.iter().filter_map(|(_, task)| task.hash.clone());
        Self {
            cache: hashes.zip(answers.iter().cycle().copied()).collect(),
            ..self.clone()
        }
    }

    /// Returns the plannable request, which explains every task, together with
    /// its plan.
    pub(crate) fn explain_every_task(&self) -> Option<(Self, ShardPlan)> {
        let plannable = self.clone().into_plannable();
        let request = Self {
            explain: plannable.tasks.iter().map(|(id, _)| id.clone()).collect(),
            ..plannable
        };
        let plan = request.plan_shards().ok()?;
        Some((request, plan))
    }
}

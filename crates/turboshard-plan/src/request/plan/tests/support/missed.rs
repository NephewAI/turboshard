//! Helpers that find which tasks a task waits for, read off a request.

use std::collections::BTreeSet;

use crate::request::cache::{CacheForce, CacheState};
use crate::request::plan::PlanRequest;
use crate::tasks::input::{CachePolicy, ScriptPresence, TaskKey, TurboTask};

impl PlanRequest {
    /// Returns whether a task has to run, which holds when it misses the cache
    /// or when all tasks do.
    pub(in super::super) fn is_missed(&self, id: &TaskKey) -> bool {
        let Some(task) = self.tasks.find_task(id) else {
            return false;
        };
        let answer = task.hash.as_ref().and_then(|hash| self.cache.get(hash));
        let hit = task.cacheable == CachePolicy::Cached
            && answer == Some(&CacheState::Hit);
        self.force == CacheForce::On || !hit
    }

    /// Returns whether a task has a script.
    pub(in super::super) fn is_scripted(&self, id: &TaskKey) -> bool {
        let script = self.tasks.find_task(id).map(|task| task.script);
        script == Some(ScriptPresence::Present)
    }

    /// Returns whether a task has a script and has to run.
    pub(in super::super) fn is_missed_script(&self, id: &TaskKey) -> bool {
        self.is_scripted(id) && self.is_missed(id)
    }

    /// Returns the scripted dependencies of a task that have to run.
    pub(in super::super) fn missed_scripts_of(
        &self,
        id: &TaskKey,
    ) -> BTreeSet<&TaskKey> {
        let own = self.tasks.find_task(id).into_iter();
        let deps = own.flat_map(|task| self.dependency_ids(task));
        deps.filter(|dep| self.is_missed_script(dep)).collect()
    }

    /// Returns the task and every task that it waits for through missed
    /// prerequisites.
    pub(in super::super) fn waited_ids<'a>(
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
    pub(in super::super) fn dependency_ids(
        &self,
        task: &TurboTask,
    ) -> Vec<&TaskKey> {
        let keys = task.deps.iter().map(|dep| self.tasks.get(dep.0));
        keys.flatten().map(|(id, _)| id).collect()
    }
}

//! Reading a request's task graph the way the properties need.

use std::collections::BTreeSet;

use crate::names::{CapName, PoolName};
use crate::plan_request::PlanRequest;
use crate::task::{ListingStatus, ScriptPresence, TaskKey, TurboTask};
use crate::task_tag::TaskTag;

impl PlanRequest {
    /// The tasks planning reaches: listed, scripted, or via scriptless ones.
    pub(in super::super) fn planned_ids(&self) -> BTreeSet<TaskKey> {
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

    /// The capabilities a task needs by the tags of its missed prerequisites.
    pub(in super::super) fn tagged_needs(
        &self,
        id: &TaskKey,
    ) -> BTreeSet<CapName> {
        let tags = self.waited_tags(id);
        let needs = tags.filter_map(|tag| match tag {
            TaskTag::Needs(name) => Some(name.clone()),
            _ => None,
        });
        needs.collect()
    }

    /// The tags of a task and of every missed prerequisite.
    fn waited_tags<'a>(
        &'a self,
        id: &'a TaskKey,
    ) -> impl Iterator<Item = &'a TaskTag> {
        let waited = self.waited_ids(id).into_iter();
        let tasks = waited.filter_map(|id| self.tasks.find_task(id));
        tasks.flat_map(TurboTask::all_tags)
    }

    /// The task with this id.
    pub(in super::super) fn find_task(
        &self,
        id: &TaskKey,
    ) -> Option<&TurboTask> {
        self.tasks.find_task(id)
    }

    /// The pins the tags of a task and its missed prerequisites name.
    pub(in super::super) fn pins_of<'a>(
        &'a self,
        id: &'a TaskKey,
    ) -> Vec<&'a PoolName> {
        let pins = self.waited_tags(id).filter_map(|tag| match tag {
            TaskTag::Pool(name) => Some(name),
            _ => None,
        });
        pins.collect()
    }
}

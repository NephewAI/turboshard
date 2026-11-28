//! Reading a request's task graph the way the properties need.

use std::collections::BTreeSet;

use crate::capability::CapabilityKind;
use crate::names::{CapName, PoolName};
use crate::plan::PlannedTask;
use crate::request::PlanRequest;
use crate::tag::TaskTag;
use crate::task::{ListingStatus, ScriptPresence, TaskKey, TurboTask};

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
            let Some(task) = self.tasks.get(id) else {
                continue;
            };
            if !seen.insert(id) {
                continue;
            }
            match task.script {
                ScriptPresence::Present => {
                    planned.insert(id.clone());
                }
                ScriptPresence::Absent => stack.extend(&task.deps),
            }
        }
        planned
    }

    /// The capabilities a task needs by its tags and its dependencies'.
    pub(in super::super) fn tagged_needs(
        &self,
        id: &TaskKey,
    ) -> BTreeSet<CapName> {
        let mut seen = BTreeSet::new();
        let mut stack = vec![id];
        let mut needs = BTreeSet::new();
        while let Some(at) = stack.pop() {
            let Some(task) = self.tasks.get(at) else {
                continue;
            };
            if !seen.insert(at) {
                continue;
            }
            task.all_tags().for_each(|tag| {
                if let TaskTag::Needs(name) = tag {
                    needs.insert(name.clone());
                }
            });
            stack.extend(&task.deps);
        }
        needs
    }

    /// The task with this id.
    pub(in super::super) fn find_task(
        &self,
        id: &TaskKey,
    ) -> Option<&TurboTask> {
        self.tasks.get(id)
    }

    /// The pins a task's tags name.
    pub(in super::super) fn pins_of(&self, id: &TaskKey) -> Vec<&PoolName> {
        let tags = self.find_task(id).into_iter().flat_map(TurboTask::all_tags);
        tags.filter_map(|tag| match tag {
            TaskTag::Pool(name) => Some(name),
            _ => None,
        })
        .collect()
    }

    /// The capabilities a task needs by its own tags.
    pub(in super::super) fn own_needs(
        &self,
        id: &TaskKey,
    ) -> BTreeSet<CapName> {
        let tags = self.find_task(id).into_iter().flat_map(TurboTask::all_tags);
        tags.filter_map(|tag| match tag {
            TaskTag::Needs(name) => Some(name.clone()),
            _ => None,
        })
        .collect()
    }

    /// Whether a capability is a host.
    pub(in super::super) fn is_host(&self, name: &CapName) -> bool {
        self.capabilities.capability_kind(name) == Some(CapabilityKind::Host)
    }

    /// The host needs among a planned task's needs.
    pub(in super::super) fn host_needs(
        &self,
        task: &PlannedTask,
    ) -> BTreeSet<CapName> {
        task.needs
            .iter()
            .filter(|name| self.is_host(name))
            .cloned()
            .collect()
    }
}

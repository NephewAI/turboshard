//! Validation of `before:` tags: the capability must be a setup that tasks may
//! precede, and the task must not wait for the setup it precedes.

use std::collections::{BTreeMap, VecDeque};

use crate::error::PlanError;
use crate::names::CapName;
use crate::request::prepared::PreparedRequest;
use crate::tasks::input::TaskKey;
use crate::tasks::tag::BeforeTagError;
use crate::tasks::tag::TaskTag;

/// Whether a tag says that its task needs the capability.
fn is_need_for(tag: &TaskTag, capability: &CapName) -> bool {
    matches!(tag, TaskTag::Needs(name) if name == capability)
}

impl PreparedRequest<'_> {
    /// Fails when the task at `at` is tagged `before:` a capability that is
    /// unknown, that turbo waits for before any task, or that the task needs
    /// itself, directly or through the tasks it depends on.
    pub(super) fn check_before_tag(
        &self,
        at: usize,
        id: &TaskKey,
        name: &CapName,
    ) -> Result<(), PlanError> {
        let task = id.clone();
        let capabilities = &self.request.capabilities;
        if capabilities.capability_kind(name).is_none() {
            return Err(BeforeTagError::Unknown {
                name: name.clone(),
                task,
                known: capabilities.capability_names(),
            }
            .into());
        }
        let mut early = capabilities.before_task_setups();
        if early.any(|(each, _)| each == name) {
            return Err(BeforeTagError::OnBeforeTasksSetup {
                task,
                capability: name.clone(),
            }
            .into());
        }
        self.find_need_chain(at, name).map_or(Ok(()), |chain| {
            Err(BeforeTagError::Deadlock {
                task,
                capability: name.clone(),
                chain,
            }
            .into())
        })
    }

    /// Finds the shortest chain of dependencies from the task at `start` to a
    /// task that needs `capability`, the task itself included, or `None` when
    /// no task it waits for needs it.
    fn find_need_chain(
        &self,
        start: usize,
        capability: &CapName,
    ) -> Option<Vec<TaskKey>> {
        let mut parents = BTreeMap::new();
        let mut todo = VecDeque::from([start]);
        while let Some(at) = todo.pop_front() {
            let (_, task) = self.find_task_at(at)?;
            if task.all_tags().any(|tag| is_need_for(tag, capability)) {
                return Some(self.list_chain_to(&parents, at));
            }
            for dep in &task.deps {
                if dep.0 != start && !parents.contains_key(&dep.0) {
                    parents.insert(dep.0, at);
                    todo.push_back(dep.0);
                }
            }
        }
        None
    }

    /// Lists the ids from the search's start down to the task at `end`, by
    /// following each task's recorded dependent.
    fn list_chain_to(
        &self,
        parents: &BTreeMap<usize, usize>,
        end: usize,
    ) -> Vec<TaskKey> {
        let path =
            std::iter::successors(Some(end), |next| parents.get(next).copied());
        let ids = path.filter_map(|step| self.find_task_at(step));
        let mut chain: Vec<_> = ids.map(|(id, _)| id.clone()).collect();
        chain.reverse();
        chain
    }
}

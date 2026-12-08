//! The [`TaskList`] type: the request's tasks ordered by key, so that a
//! dependency is an index.

use std::collections::BTreeMap;
use std::ops::Deref;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};

use super::{TaskIndex, TaskKey, TurboTask};
use crate::error::PlanError;

/// # Ordered Task List
///
/// The request's tasks, ordered by key. Each dependency is the position of
/// another task in the list.
///
/// # Examples
///
/// ```
/// use turboshard_plan::TaskList;
///
/// assert!(TaskList::default().is_empty());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct TaskList(
    #[generator(
        produce::<BTreeMap<_, _>>()
            .with()
            .len(0usize..=8)
            .map_gen(list_in_range)
    )]
    Vec<(TaskKey, TurboTask)>,
);

/// Sorts the tasks and moves each dependency to the position of another task,
/// for generated input.
fn list_in_range(
    map: BTreeMap<TaskKey, TurboTask>,
) -> Vec<(TaskKey, TurboTask)> {
    let len = map.len();
    let span = len.saturating_sub(1).max(1);
    let tasks = map.into_iter().enumerate();
    let fixed = tasks.map(|(at, (key, task))| {
        let moved = task.deps.iter().map(|dep| {
            let step = dep.0.checked_rem(span).unwrap_or(0);
            at.saturating_add(1).saturating_add(step).checked_rem(len)
        });
        let deps = moved.flatten().filter(|dep| *dep != at);
        let deps = deps.map(TaskIndex).collect();
        (key, TurboTask { deps, ..task })
    });
    fixed.collect()
}

impl TaskList {
    /// # Task List Constructor
    ///
    /// Builds the list, and fails unless the keys ascend and every dependency
    /// is another task.
    pub fn new(tasks: Vec<(TaskKey, TurboTask)>) -> Result<Self, PlanError> {
        let len = tasks.len();
        let pairs = tasks.iter().zip(tasks.iter().skip(1));
        let unordered = pairs
            .filter(|(before, after)| before.0 >= after.0)
            .map(|(_, after)| PlanError::UnorderedTasks(after.0.clone()));
        let fault = |at: usize, key: &TaskKey, dep: &TaskIndex| {
            let task = key.clone();
            match (dep.0 == at, dep.0 >= len) {
                (true, _) => Some(PlanError::SelfDependency(task)),
                (_, true) => {
                    Some(PlanError::DependencyOutOfRange { task, index: *dep })
                }
                _ => None,
            }
        };
        let numbered = tasks.iter().enumerate();
        let faults = numbered.flat_map(|(at, (key, task))| {
            task.deps.iter().filter_map(move |dep| fault(at, key, dep))
        });
        let first = unordered.chain(faults).next();
        first.map_or(Ok(Self(tasks)), Err)
    }

    /// # Task Lookup
    ///
    /// Returns the task with this key, or `None` when the list has no such
    /// task.
    #[must_use]
    pub fn find_task(&self, key: &TaskKey) -> Option<&TurboTask> {
        let found = self.0.binary_search_by(|(other, _)| other.cmp(key));
        found
            .ok()
            .and_then(|at| self.0.get(at))
            .map(|(_, task)| task)
    }

    /// # Task Mapping
    ///
    /// Returns the list with each task replaced by what `change` makes of it.
    #[must_use]
    pub fn map_tasks(
        self,
        mut change: impl FnMut(&TaskKey, TurboTask) -> TurboTask,
    ) -> Self {
        let tasks = self.0.into_iter();
        Self(
            tasks
                .map(|(key, task)| {
                    let task = change(&key, task);
                    (key, task)
                })
                .collect(),
        )
    }
}

impl Deref for TaskList {
    type Target = [(TaskKey, TurboTask)];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'a> IntoIterator for &'a TaskList {
    type Item = &'a (TaskKey, TurboTask);
    type IntoIter = std::slice::Iter<'a, (TaskKey, TurboTask)>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

#[cfg(test)]
mod task_list_tests;

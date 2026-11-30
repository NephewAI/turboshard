//! The request's tasks, ordered by key, so a dependency is an index.

use std::collections::BTreeMap;
use std::ops::Deref;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};

use super::{TaskIndex, TaskKey, TurboTask};

/// What stops a list of tasks from holding its dependencies as positions.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TaskListError {
    /// The keys don't ascend, so a position isn't the key's rank.
    #[error("task {0} is not after the task before it in key order")]
    Unordered(TaskKey),
    /// A dependency points past the last task.
    #[error("task {task} depends on position {index:?}, past the last task")]
    OutOfRange {
        /// The task that lists it.
        task: TaskKey,
        /// The position it names.
        index: TaskIndex,
    },
    /// A task depends on itself.
    #[error("task {0} depends on itself")]
    SelfDependency(TaskKey),
}

/// The tasks ordered by key, each dependency another task's position.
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

/// Sorted tasks with each dependency moved to another task's position.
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
    /// The tasks, when their keys ascend and every dependency is another task.
    pub fn new(
        tasks: Vec<(TaskKey, TurboTask)>,
    ) -> Result<Self, TaskListError> {
        let len = tasks.len();
        let pairs = tasks.iter().zip(tasks.iter().skip(1));
        let unordered = pairs
            .filter(|(before, after)| before.0 >= after.0)
            .map(|(_, after)| TaskListError::Unordered(after.0.clone()));
        let fault = |at: usize, key: &TaskKey, dep: &TaskIndex| {
            let task = key.clone();
            match (dep.0 == at, dep.0 >= len) {
                (true, _) => Some(TaskListError::SelfDependency(task)),
                (_, true) => {
                    Some(TaskListError::OutOfRange { task, index: *dep })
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

    /// The task with this key.
    #[must_use]
    pub fn find_task(&self, key: &TaskKey) -> Option<&TurboTask> {
        let found = self.0.binary_search_by(|(other, _)| other.cmp(key));
        found
            .ok()
            .and_then(|at| self.0.get(at))
            .map(|(_, task)| task)
    }

    /// The list with each task replaced by what `change` makes of it.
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
mod tests;

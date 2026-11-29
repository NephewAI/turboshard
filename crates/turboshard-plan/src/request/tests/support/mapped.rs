//! Mapping over a request's tasks.

use crate::task::{TaskKey, TaskList, TurboTask};

impl TaskList {
    /// The list with each task replaced by what `change` makes of it.
    pub(in super::super) fn mapped(
        &self,
        mut change: impl FnMut(&TaskKey, TurboTask) -> TurboTask,
    ) -> Self {
        let tasks = self
            .iter()
            .map(|(id, task)| (id.clone(), change(id, task.clone())));
        Self::new(tasks.collect()).unwrap_or_default()
    }
}

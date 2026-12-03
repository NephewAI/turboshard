//! The capabilities each task waits for.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::{CapName, TaskKey};

/// The capabilities each task waits for, from the graph's tags.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskNeeds(pub BTreeMap<TaskKey, BTreeSet<CapName>>);

impl TaskNeeds {
    /// The same needs, cut to the capabilities in `enabled`.
    pub(super) fn restrict_to(&self, enabled: &BTreeSet<CapName>) -> Self {
        let cut = self.0.iter().map(|(task, wanted)| {
            let wanted = wanted.iter().filter(|cap| enabled.contains(cap));
            (task.clone(), wanted.cloned().collect())
        });
        Self(cut.collect())
    }

    /// What `task` waits for.
    pub(super) fn get_needs(&self, task: &TaskKey) -> BTreeSet<CapName> {
        self.0.get(task).cloned().unwrap_or_default()
    }
}

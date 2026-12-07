//! The map from each task to the capabilities it waits for.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::{CapName, TaskKey};

/// # Task Capability Needs
///
/// The setup capabilities that each task waits for, derived from the graph's
/// tags.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskNeeds(pub BTreeMap<TaskKey, BTreeSet<CapName>>);

impl TaskNeeds {
    /// Returns the same needs, cut down to the capabilities in `enabled`.
    pub(super) fn restrict_to(&self, enabled: &BTreeSet<CapName>) -> Self {
        let cut = self.0.iter().map(|(task, wanted)| {
            let wanted = wanted.iter().filter(|cap| enabled.contains(cap));
            (task.clone(), wanted.cloned().collect())
        });
        Self(cut.collect())
    }

    /// Returns what `task` waits for, or an empty set when it waits for
    /// nothing.
    pub(super) fn get_needs(&self, task: &TaskKey) -> BTreeSet<CapName> {
        self.0.get(task).cloned().unwrap_or_default()
    }
}

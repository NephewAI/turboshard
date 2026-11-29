//! What the entry says of one task.

use std::collections::BTreeMap;

use turboshard_plan::{EnvVar, MatrixTask, Rendered};

/// What the entry says of one task.
#[derive(Debug, Clone, Default)]
pub(super) struct PlannedTask {
    /// Planned seconds; a task the entry doesn't list counts as zero.
    pub(super) seconds: f64,
    /// The overlay environment of this task.
    pub(super) overlay: BTreeMap<EnvVar, Rendered>,
}

impl PlannedTask {
    /// What `task` plans.
    pub(super) fn from_task(task: &MatrixTask) -> Self {
        Self {
            seconds: f64::from(task.seconds.0),
            overlay: task.env.clone(),
        }
    }
}

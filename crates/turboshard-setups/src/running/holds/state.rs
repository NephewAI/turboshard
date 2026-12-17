//! The state of one setup's gate.

use std::collections::BTreeSet;

use turboshard_plan::{TaskEnd, TaskKey};

/// Where a setup's gate stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::running) enum HoldState {
    /// Some of the tasks have not ended yet.
    Waiting(BTreeSet<TaskKey>),
    /// Every task ended well, so the setup may start.
    Open,
    /// A task failed or never ended, so the setup never starts.
    Closed,
}

impl HoldState {
    /// Creates the state of a gate on `tasks`, which is open when there are
    /// none.
    pub(super) fn from_tasks(tasks: &BTreeSet<TaskKey>) -> Self {
        if tasks.is_empty() {
            Self::Open
        } else {
            Self::Waiting(tasks.clone())
        }
    }

    /// Notes that a task ended, and returns whether the gate opened or closed.
    pub(super) fn note_end(&mut self, task: &TaskKey, end: TaskEnd) -> bool {
        let next = match &mut *self {
            Self::Waiting(rest) => {
                let held = rest.remove(task);
                match (held, end, rest.is_empty()) {
                    (true, TaskEnd::Failed, _) => Some(Self::Closed),
                    (true, TaskEnd::Succeeded, true) => Some(Self::Open),
                    (false, ..) | (true, TaskEnd::Succeeded, false) => None,
                }
            }
            Self::Open | Self::Closed => None,
        };
        next.map(|state| *self = state).is_some()
    }

    /// Closes a gate that still waits, and returns whether it did.
    pub(super) fn close_if_waiting(&mut self) -> bool {
        matches!(self, Self::Waiting(_))
            .then(|| *self = Self::Closed)
            .is_some()
    }
}

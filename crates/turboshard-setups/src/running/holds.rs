//! This module holds the gates that keep a setup from starting until the
//! tasks tagged `before:` it have ended.

mod state;

use std::collections::{BTreeMap, BTreeSet};

use tokio::sync::watch;
use turboshard_plan::{CapName, TaskEnd, TaskKey};

pub(super) use self::state::HoldState;

/// The gate of each setup that tasks hold back.
#[derive(Debug)]
pub(super) struct SetupHolds(BTreeMap<CapName, watch::Sender<HoldState>>);

impl SetupHolds {
    /// Creates a gate for each setup in `holds`, which lists the tasks that
    /// must end before the setup starts.
    pub(super) fn from_holds(
        holds: &BTreeMap<CapName, BTreeSet<TaskKey>>,
    ) -> Self {
        let gates = holds.iter().map(|(cap, tasks)| {
            let (gate, _) = watch::channel(HoldState::from_tasks(tasks));
            (cap.clone(), gate)
        });
        Self(gates.collect())
    }

    /// Gives a receiver on the setup's gate, or `None` when nothing holds the
    /// setup back.
    pub(super) fn subscribe_to(
        &self,
        cap: &CapName,
    ) -> Option<watch::Receiver<HoldState>> {
        self.0.get(cap).map(watch::Sender::subscribe)
    }

    /// Tells every gate that waits for the task that it ended.
    pub(super) fn note_task_end(&self, task: &TaskKey, end: TaskEnd) {
        self.0.values().for_each(|gate| {
            gate.send_if_modified(|state| state.note_end(task, end));
        });
    }

    /// Closes every gate that still waits.
    pub(super) fn close_waiting(&self) {
        self.0.values().for_each(|gate| {
            gate.send_if_modified(HoldState::close_if_waiting);
        });
    }
}

/// Waits until the gate opens or closes, and returns whether it opened. A gate
/// that is dropped counts as closed.
pub(super) async fn wait_for_open(
    mut gate: watch::Receiver<HoldState>,
) -> bool {
    gate.wait_for(|state| !matches!(state, HoldState::Waiting(_)))
        .await
        .is_ok_and(|state| *state == HoldState::Open)
}

#[cfg(test)]
mod holds_tests;

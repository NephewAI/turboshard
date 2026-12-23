//! How much of a runner's memory its tasks hold.

use std::collections::BTreeMap;

use turboshard_plan::{RunnerRam, TaskKey, TaskRam};

/// The memory of one runner and the tasks that hold some of it.
#[derive(Debug)]
pub(crate) struct RamAccount {
    /// What each task needs.
    needs: TaskRam,
    /// The memory of the runner.
    room: RunnerRam,
    /// The memory that each task holds until it finishes.
    pub(crate) taken: BTreeMap<TaskKey, RunnerRam>,
}

impl RamAccount {
    /// Opens the account of a runner with `room` gigabytes.
    pub(crate) const fn new(needs: TaskRam, room: RunnerRam) -> Self {
        Self {
            needs,
            room,
            taken: BTreeMap::new(),
        }
    }

    /// Returns the memory that `task` needs.
    fn read_need(&self, task: &TaskKey) -> RunnerRam {
        RunnerRam(self.needs.find_need(task).0.get().into())
    }

    /// Whether `task` fits beside the tasks that hold memory. It always fits
    /// alone.
    pub(crate) fn has_room_for(&self, task: &TaskKey) -> bool {
        let taken = self.taken.values().map(|taken| taken.0);
        let taken = taken.fold(0, u32::saturating_add);
        let wanted = taken.saturating_add(self.read_need(task).0);
        self.taken.is_empty() || wanted <= self.room.0
    }

    /// Gives `task` the memory it needs.
    pub(crate) fn charge_task(&mut self, task: &TaskKey) {
        self.taken.insert(task.clone(), self.read_need(task));
    }

    /// Takes the memory of `task` back.
    pub(crate) fn release_task(&mut self, task: &TaskKey) {
        self.taken.remove(task);
    }
}

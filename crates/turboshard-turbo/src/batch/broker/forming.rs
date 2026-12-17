//! The state of the batches that are forming: their seats and groups.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use turborepo_process::Command;
use turboshard_plan::{BatchDefinition, TaskKey};

use crate::batch::ScriptPath;
use crate::batch::stand_in::SeatDir;

/// Where a member of a forming batch stands.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum SeatState {
    /// Its command has not been built and it has not finished.
    Waiting,
    /// Its stand-in will wait for the batch's answer.
    Connected,
    /// It finished without running its command, such as on a cache hit.
    Gone,
}

/// One member of a forming batch.
pub(super) struct BatchSeat {
    /// The member's task.
    pub(super) task: TaskKey,
    /// The member's package directory.
    pub(super) dir: String,
    /// Where the member stands.
    pub(super) state: SeatState,
    /// The directory it shares with its stand-in, once connected.
    pub(super) folder: Option<SeatDir>,
    /// The environment its command was built with, once connected.
    pub(super) env: Vec<(String, String)>,
}

impl BatchSeat {
    /// Makes the seat of the member `task` in package directory `dir`, which
    /// waits for its command.
    pub(super) fn make_waiting(task: &TaskKey, dir: &str) -> Self {
        Self {
            task: task.clone(),
            dir: dir.to_owned(),
            state: SeatState::Waiting,
            folder: None,
            env: Vec::new(),
        }
    }
}

/// A batch that is forming: members picked together whose commands the
/// broker waits for.
pub(super) struct FormingGroup {
    /// The definition that all members share.
    pub(super) definition: Arc<BatchDefinition>,
    /// The members.
    pub(super) seats: Vec<BatchSeat>,
}

impl FormingGroup {
    /// Connects the seat of `task`, with its directory under `scratch`, to a
    /// stand-in that replaces `command`, whose tail finds the executables that
    /// `script_path` gives its package; a seat whose directory cannot be made
    /// is gone, so its command runs as it is. Gives the seat's directory when
    /// it connected.
    pub(super) fn connect_seat(
        &mut self,
        task: &TaskKey,
        scratch: &Path,
        env: Vec<(String, String)>,
        (command, script_path): (&mut Command, &ScriptPath),
    ) -> Option<SeatDir> {
        let tail = self.definition.tail.clone();
        let index = self.seats.iter().position(|seat| seat.task == *task);
        let folder =
            index.map(|at| SeatDir::create_at(scratch.join(at.to_string())));
        let dir = index
            .and_then(|at| self.seats.get(at))
            .map(|seat| seat.dir.clone());
        if let Some(Ok(folder)) = &folder {
            let bins = script_path.render_path(dir.as_deref(), None);
            let bins = bins.unwrap_or_default();
            folder.wrap_command(tail.as_ref(), &bins, command);
        }
        let seat = index.and_then(|at| self.seats.get_mut(at));
        seat.and_then(|seat| {
            let made = folder.and_then(Result::ok);
            seat.state = made
                .as_ref()
                .map_or(SeatState::Gone, |_| SeatState::Connected);
            seat.env = env;
            seat.folder.clone_from(&made);
            made
        })
    }
}

/// The batches that are forming.
#[derive(Default)]
pub(super) struct FormingBatches {
    /// The number the next group gets.
    pub(super) next: u32,
    /// The groups by number.
    pub(super) groups: BTreeMap<u32, FormingGroup>,
    /// The group of each task in one.
    pub(super) group_of: BTreeMap<TaskKey, u32>,
}

impl FormingBatches {
    /// Starts waiting for the members of `group`.
    pub(super) fn add_group(&mut self, group: FormingGroup) {
        let number = self.next;
        self.next = number.wrapping_add(1);
        group.seats.iter().for_each(|seat| {
            self.group_of.insert(seat.task.clone(), number);
        });
        self.groups.insert(number, group);
    }

    /// Notes that `task` finished, so that a seat still waiting for its
    /// command is gone.
    pub(super) fn release_seat(&mut self, number: u32, task: &TaskKey) {
        let group = self.groups.get_mut(&number);
        let seat = group.and_then(|group| {
            group.seats.iter_mut().find(|seat| seat.task == *task)
        });
        seat.filter(|seat| seat.state == SeatState::Waiting)
            .into_iter()
            .for_each(|seat| seat.state = SeatState::Gone);
    }

    /// Takes group `number` out once none of its members is waiting.
    pub(super) fn take_settled(&mut self, number: u32) -> Option<FormingGroup> {
        let settled = self.groups.get(&number).is_some_and(|group| {
            group
                .seats
                .iter()
                .all(|seat| seat.state != SeatState::Waiting)
        });
        self.group_of.retain(|_, held| !settled || *held != number);
        settled.then(|| self.groups.remove(&number)).flatten()
    }
}

/// Takes a lock whose holder never panics.
pub(super) fn take_lock<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

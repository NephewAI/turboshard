//! The seat directories of connected members, read for a failed tail once the
//! member finishes.

use std::collections::BTreeMap;
use std::sync::Mutex;

use turboshard_plan::TaskKey;

use super::forming::take_lock;
use crate::batch::BATCH_LOG_TARGET;
use crate::batch::stand_in::SeatDir;

/// The seat directory of each connected member whose tail may fail.
#[derive(Default)]
pub(super) struct MemberTails(Mutex<BTreeMap<TaskKey, SeatDir>>);

impl MemberTails {
    /// Remembers the seat directory of the connected member `task`.
    pub(super) fn remember_seat(&self, task: &TaskKey, folder: SeatDir) {
        take_lock(&self.0).insert(task.clone(), folder);
    }

    /// Logs the exit of `task`'s tail when it failed.
    pub(super) fn log_failure(&self, task: &TaskKey) {
        let folder = take_lock(&self.0).remove(task);
        let exit = folder.and_then(|folder| folder.read_tail_exit());
        exit.map(|exit| {
            tracing::info!(
                target: BATCH_LOG_TARGET,
                "batch `{}`: the tail of `{task}` failed with exit {exit}",
                task.task,
            );
        })
        .unwrap_or_default();
    }
}

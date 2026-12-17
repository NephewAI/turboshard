//! The broker that groups ready members into batches, runs each batch's
//! command once and answers each member's stand-in.

mod batch_run;
mod forming;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tokio::task::JoinSet;
use turborepo_process::Command;
use turboshard_plan::TaskKey;

use self::batch_run::BatchRun;
use self::forming::{BatchSeat, FormingBatches, FormingGroup, take_lock};
use super::discovery::BatchMember;

/// # Batch Broker
///
/// Groups the ready members of a shard into batches, runs each batch's command
/// once and answers each member's stand-in with its share of the report.
pub(crate) struct BatchBroker {
    /// The directory that holds the seat directories, removed when dropped.
    scratch: tempfile::TempDir,
    /// The repository root, where batch commands run.
    root: PathBuf,
    /// The environment that batch commands start with.
    base_env: Vec<(String, String)>,
    /// The tasks that run in batches.
    members: BTreeMap<TaskKey, BatchMember>,
    /// The batches that are forming.
    forming: Mutex<FormingBatches>,
    /// The batch commands that are running, stopped when the broker drops.
    runs: Mutex<JoinSet<()>>,
}

impl BatchBroker {
    /// Opens a broker for `members` with its seat directories under
    /// `scratch`; `None` when there are no members or the directory cannot be
    /// made.
    pub(crate) fn open_for(
        members: BTreeMap<TaskKey, BatchMember>,
        root: PathBuf,
        scratch: &Path,
        base_env: Vec<(String, String)>,
    ) -> Option<Self> {
        let made = tempfile::Builder::new()
            .prefix("turboshard-batch-")
            .tempdir_in(scratch);
        let scratch = made.ok().filter(|_| !members.is_empty())?;
        Some(Self {
            scratch,
            root,
            base_env,
            members,
            forming: Mutex::default(),
            runs: Mutex::default(),
        })
    }

    /// Picks the ready tasks that run in one batch with `picked`, as indices
    /// into `ready`, and starts waiting for the batch's members.
    pub(crate) fn group_ready(
        &self,
        picked: &TaskKey,
        ready: &[TaskKey],
    ) -> Vec<usize> {
        let Some(member) = self.members.get(picked) else {
            return Vec::new();
        };
        let room = usize::from(u16::from(member.definition.max_members));
        let mates: Vec<usize> = ready
            .iter()
            .enumerate()
            .filter(|(_, task)| {
                task.task == picked.task && self.members.contains_key(task)
            })
            .map(|(index, _)| index)
            .take(room.saturating_sub(1))
            .collect();
        let tasks = std::iter::once(picked)
            .chain(mates.iter().filter_map(|index| ready.get(*index)));
        let seats = tasks.filter_map(|task| {
            Some(BatchSeat::make_waiting(task, &self.members.get(task)?.dir))
        });
        let definition = member.definition.clone();
        let group = FormingGroup {
            definition,
            seats: seats.collect(),
        };
        if !mates.is_empty() {
            self.add_group(group);
        }
        mates
    }

    /// Starts waiting for the members of `group`.
    fn add_group(&self, group: FormingGroup) {
        let mut forming = take_lock(&self.forming);
        let number = forming.next;
        forming.next = number.wrapping_add(1);
        group.seats.iter().for_each(|seat| {
            forming.group_of.insert(seat.task.clone(), number);
        });
        forming.groups.insert(number, group);
    }

    /// Runs the command of `task` under a stand-in when it is in a forming
    /// batch; `env` is the environment the command was built with.
    pub(crate) fn connect_member(
        &self,
        task: &TaskKey,
        env: Vec<(String, String)>,
        command: &mut Command,
    ) {
        let mut forming = take_lock(&self.forming);
        let Some(number) = forming.group_of.get(task).copied() else {
            return;
        };
        let scratch = self.scratch.path().join(number.to_string());
        if let Some(group) = forming.groups.get_mut(&number) {
            group.connect_seat(task, &scratch, env, command);
        }
        self.start_if_settled(&mut forming, number);
    }

    /// Notes that `task` finished, which frees its batch to run without it
    /// when it never built its command.
    pub(crate) fn release_member(&self, task: &TaskKey) {
        let mut forming = take_lock(&self.forming);
        let Some(number) = forming.group_of.get(task).copied() else {
            return;
        };
        forming.release_seat(number, task);
        self.start_if_settled(&mut forming, number);
    }

    /// Runs group `number` once none of its members is waiting.
    fn start_if_settled(&self, forming: &mut FormingBatches, number: u32) {
        let Some(group) = forming.take_settled(number) else {
            return;
        };
        let batch = BatchRun {
            group,
            root: self.root.clone(),
            base_env: self.base_env.clone(),
        };
        take_lock(&self.runs).spawn(batch.run_and_answer());
    }
}

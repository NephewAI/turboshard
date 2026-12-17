//! The broker that groups ready members into batches, runs each batch's
//! command once and answers each member's stand-in.

mod batch_run;
mod forming;
mod tails;

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use tokio::task::JoinSet;
use turborepo_process::Command;
use turboshard_plan::TaskKey;

use self::batch_run::BatchRun;
use self::forming::{BatchSeat, FormingBatches, FormingGroup, take_lock};
use self::tails::MemberTails;
use super::discovery::BatchMember;
use super::pool::{BatchPools, TaskDependents};
use super::{AloneTally, ScriptPath};

/// # Batch Broker
///
/// Groups the ready members of a shard into batches, runs each batch's command
/// once and answers each member's stand-in with its share of the report.
pub(crate) struct BatchBroker {
    /// The directory that holds the seat directories, removed when dropped.
    scratch: tempfile::TempDir,
    /// The repository root, where batch commands run, and the executable
    /// directories that they and the tails see.
    script_path: ScriptPath,
    /// The environment that batch commands start with.
    base_env: Vec<(String, String)>,
    /// The tasks that run in batches.
    members: BTreeMap<TaskKey, BatchMember>,
    /// The pools that hold the ready members back until their batch starts.
    pub(crate) pools: Arc<BatchPools>,
    /// The batches that are forming.
    forming: Mutex<FormingBatches>,
    /// The seat directory of each connected member whose tail may fail.
    tails: MemberTails,
    /// The batch commands that are running, stopped when the broker drops.
    runs: Mutex<JoinSet<()>>,
}

impl BatchBroker {
    /// Opens a broker for `members` with its seat directories under
    /// `scratch`; `None` when there are no members or the directory cannot be
    /// made. `dependents` says which tasks wait on which.
    pub(crate) fn open_for(
        members: BTreeMap<TaskKey, BatchMember>,
        dependents: TaskDependents,
        script_path: ScriptPath,
        scratch: &Path,
        base_env: Vec<(String, String)>,
    ) -> Option<Self> {
        let made = tempfile::Builder::new()
            .prefix("turboshard-batch-")
            .tempdir_in(scratch)
            .inspect_err(|error| {
                let place = scratch.display();
                let reason =
                    format!("the scratch directory failed: {place}: {error}");
                members.keys().collect::<AloneTally>().log_reason(&reason);
            });
        let scratch = made.ok().filter(|_| !members.is_empty())?;
        Some(Self {
            scratch,
            script_path,
            base_env,
            pools: Arc::new(BatchPools::new(&members, dependents)),
            members,
            forming: Mutex::default(),
            tails: MemberTails::default(),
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
        let mates = self.pools.take_batch_mates(picked, ready);
        let tasks = std::iter::once(picked)
            .chain(mates.iter().filter_map(|index| ready.get(*index)));
        let seats = tasks.filter_map(|task| {
            Some(BatchSeat::make_waiting(task, &self.members.get(task)?.dir))
        });
        self.members
            .get(picked)
            .filter(|_| !mates.is_empty())
            .map(|member| {
                let definition = member.definition.clone();
                let seats = seats.collect();
                let group = FormingGroup { definition, seats };
                take_lock(&self.forming).add_group(group);
            })
            .unwrap_or_default();
        mates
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
        let connected = forming.groups.get_mut(&number).and_then(|group| {
            let wrapping = (command, &self.script_path);
            group.connect_seat(task, &scratch, env, wrapping)
        });
        connected
            .map(|folder| self.tails.remember_seat(task, folder))
            .unwrap_or_default();
        self.start_if_settled(&mut forming, number);
    }

    /// Notes that `task` finished, which frees its batch to run without it
    /// when it never built its command, and logs its failed tail.
    pub(crate) fn release_member(&self, task: &TaskKey) {
        self.tails.log_failure(task);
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
            script_path: self.script_path.clone(),
            base_env: self.base_env.clone(),
        };
        take_lock(&self.runs).spawn(batch.run_and_answer());
    }
}

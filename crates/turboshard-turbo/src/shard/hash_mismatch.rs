//! Finds the first task whose hash in the run summary differs from the plan's
//! hash, and the components of the hash that explain it.

mod cause;
mod changes;
mod lookup;
mod report;

use turboshard_plan::{MatrixEntry, TaskHash, TaskKey};

pub use self::cause::HashCause;
pub use self::changes::{
    DependencyChange, EnvChange, HashPart, InputChange, PartChange,
};
use self::lookup::HashLookup;
pub use self::report::CauseReport;
use super::shared_walk::SharedWalk;
use crate::shard::RunSummary;

#[cfg(test)]
mod hash_mismatch_tests;

/// # Plan Hash Mismatch
///
/// The first task, in dependency order, whose hash in the shard differs from
/// the hash in the plan, with the components of its hash that differ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashMismatch {
    /// The task whose hashes differ.
    pub task: TaskKey,
    /// The hash that the plan holds for the task.
    pub plan: TaskHash,
    /// The hash that turbo computed for the task in this shard.
    pub turbo: TaskHash,
    /// The components of the hash that differ, ordered as the cause variants
    /// are declared. Empty means that no component the shard can compare
    /// differs.
    pub causes: Vec<HashCause>,
}

impl HashMismatch {
    /// Finds the task of the entry that differs from the plan and whose
    /// difference is not inherited from a dependency, or else the first by id,
    /// with the components that differ besides the input files.
    pub(super) fn find_in_summary(
        entry: &MatrixEntry,
        summary: &RunSummary,
    ) -> Option<Self> {
        let lookup = HashLookup::new(entry, summary);
        entry
            .tasks
            .iter()
            .filter_map(|task| {
                let plan = task.hash.as_ref()?;
                let shard = lookup.find_summary(&task.id)?;
                let turbo = shard.hash.as_ref()?;
                (turbo != plan).then(|| Self {
                    task: task.id.clone(),
                    plan: plan.clone(),
                    turbo: turbo.clone(),
                    causes: HashCause::list_task_causes(task, shard, &lookup),
                })
            })
            .min_by_key(|mismatch| {
                let inherited =
                    mismatch.causes.iter().any(HashCause::is_inherited);
                (inherited, mismatch.task.clone())
            })
    }

    /// Adds the input files that differ between the plan's shared walk, redone
    /// here, and the files that turbo hashed in this shard.
    pub(super) async fn with_input_changes(
        self,
        walk: &SharedWalk<'_>,
        summary: &RunSummary,
    ) -> Self {
        let shard = summary
            .tasks
            .iter()
            .find(|task| task.task_id == self.task)
            .map(|task| &task.hashing);
        let cause = walk.read_task_inputs(&self.task).await.map_or_else(
            |error| Some(HashCause::InputsUnreadable(error.to_string())),
            |planned| {
                let changes = shard.map(|shard| {
                    InputChange::list_changes(
                        &shard.directory,
                        &planned,
                        &shard.inputs,
                    )
                });
                changes.and_then(HashCause::from_input_changes)
            },
        );
        self.with_cause(cause)
    }

    /// Adds a cause and keeps the causes ordered.
    fn with_cause(self, cause: Option<HashCause>) -> Self {
        let mut causes: Vec<HashCause> =
            self.causes.into_iter().chain(cause).collect();
        causes.sort();
        Self { causes, ..self }
    }
}

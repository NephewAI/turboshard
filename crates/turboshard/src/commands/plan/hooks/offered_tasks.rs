//! The tasks a held-back hook is asked about.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use turboshard_plan::{TaskHash, TaskKey};
use turboshard_turbo::{LoadedGraph, TraceFindings};

/// # Offered Task
///
/// A task that would be skipped if some files it read had not changed, as the
/// hook reads it from the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(in crate::commands::plan) struct OfferedTask {
    /// The task's identifier.
    pub(super) task: TaskKey,
    /// The directory of the task's package, relative to the repository root.
    directory: String,
    /// The hash under which turbo's cache holds what the task made when its
    /// trace was recorded.
    hash: TaskHash,
    /// Every path the task read that the commit has otherwise, relative to the
    /// repository root.
    changed: BTreeSet<String>,
}

impl OfferedTask {
    /// Lists the tasks that only changed files keep from being skipped. A task
    /// in `planned` at the hash it has now is left out: a run set out to do it
    /// and turbo's cache holds no pass, so it may have failed.
    pub(in crate::commands::plan) fn list_offered(
        findings: &TraceFindings,
        graph: &LoadedGraph,
        planned: &BTreeSet<(TaskKey, TaskHash)>,
    ) -> Vec<Self> {
        let dirs: &BTreeMap<_, _> = &graph.packages.dirs;
        let tasks = &graph.graph.tasks;
        let offered = findings.changed.iter().filter_map(|(task, found)| {
            let now = tasks.find_task(task)?.hash.clone()?;
            let hash = found.trace.identity().task_hash.clone()?;
            let directory = dirs.get(&task.package)?.clone();
            (!planned.contains(&(task.clone(), now))).then(|| Self {
                task: task.clone(),
                directory,
                hash,
                changed: found.changed.clone(),
            })
        });
        offered.collect()
    }
}

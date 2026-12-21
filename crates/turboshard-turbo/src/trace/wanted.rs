//! Which stored traces the plan needs, and the ones it keeps.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::{CachePolicy, ReportCount, TaskHash, TaskKey, TaskList};

use super::key::{TaskBasis, WeakKey};
use super::stored::{StoredBundle, StoredTrace};

/// What the plan needs of one task's traces.
#[derive(Debug, Clone)]
struct Want {
    /// The weak key a trace must have been recorded under.
    weak: WeakKey,
    /// Whether the task missed turbo's cache, which needs every candidate; a
    /// task that hit needs only the trace recorded at its hash.
    missed: bool,
    /// The task's hash.
    hash: Option<TaskHash>,
}

/// # Wanted Traces
///
/// The traces the plan needs: for each cacheable task, the traces recorded
/// under its weak key when it missed turbo's cache, and the newest one
/// recorded at its hash when it did not.
#[derive(Debug, Clone, Default)]
pub struct TraceWanted(BTreeMap<TaskKey, Want>);

impl TraceWanted {
    /// # List Wanted Traces
    ///
    /// Lists what the plan needs of the traces of `tasks`, of which `missed`
    /// missed turbo's cache.
    #[must_use]
    pub fn list_wanted(tasks: &TaskList, missed: &BTreeSet<TaskKey>) -> Self {
        Self(
            tasks
                .iter()
                .filter(|(_, task)| task.cacheable == CachePolicy::Cached)
                .filter_map(|(key, task)| {
                    let parts = task.parts.as_ref()?;
                    let basis = TaskBasis {
                        definition: parts.definition.clone(),
                    };
                    Some((
                        key.clone(),
                        Want {
                            weak: WeakKey::derive_weak_key(&basis),
                            missed: missed.contains(key),
                            hash: task.hash.clone(),
                        },
                    ))
                })
                .collect(),
        )
    }

    /// Whether `candidates` should take `trace`.
    fn is_needed(
        &self,
        trace: &StoredTrace,
        candidates: &TraceCandidates,
    ) -> bool {
        let identity = trace.identity();
        self.0.get(&identity.task).is_some_and(|want| {
            identity.weak_key.as_ref() == Some(&want.weak)
                && (want.missed
                    || (identity.task_hash.is_some()
                        && identity.task_hash == want.hash
                        && candidates
                            .list_task_candidates(&identity.task)
                            .is_empty()))
        })
    }
}

/// # Trace Candidates
///
/// The stored traces the plan keeps, grouped by task and each task's newest
/// first when the traces were offered newest first.
#[derive(Debug, Clone, Default)]
pub struct TraceCandidates(BTreeMap<TaskKey, Vec<StoredTrace>>);

impl TraceCandidates {
    /// # Keep Wanted Traces
    ///
    /// Adds the traces of `bundle` that `wanted` names, and drops the rest
    /// undecoded.
    #[must_use]
    pub fn keep_wanted(
        self,
        bundle: StoredBundle,
        wanted: &TraceWanted,
    ) -> Self {
        bundle.traces.into_iter().fold(self, |mut kept, trace| {
            if wanted.is_needed(&trace, &kept) {
                kept.0
                    .entry(trace.identity().task.clone())
                    .or_default()
                    .push(trace);
            }
            kept
        })
    }

    /// # List Task Candidates
    ///
    /// Gives the kept traces of a task, in the order they were offered.
    #[must_use]
    pub fn list_task_candidates(&self, key: &TaskKey) -> &[StoredTrace] {
        self.0.get(key).map_or(&[], Vec::as_slice)
    }

    /// # Count Kept Traces
    ///
    /// Counts the traces kept.
    #[must_use]
    pub fn count_kept(&self) -> ReportCount {
        ReportCount::from(self.0.values().map(Vec::len).sum::<usize>())
    }
}

#[cfg(test)]
mod wanted_tests;

//! Which stored traces the plan needs.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::{CachePolicy, TaskHash, TaskKey, TaskList};

use super::format::TraceIdentity;
use super::key::{TaskBasis, WeakKey};

/// What the plan needs of one cacheable task's traces.
#[derive(Debug, Clone)]
struct Want {
    /// The weak key a trace must have been recorded under, or `None` for a
    /// task without hash parts, which no trace can stand for.
    weak: Option<WeakKey>,
    /// The key that stands in for the weak one when another architecture
    /// recorded the trace.
    portable: Option<WeakKey>,
    /// Whether the task missed turbo's cache, which needs every candidate; a
    /// task that hit needs only the trace recorded at its hash.
    missed: bool,
    /// The task's hash.
    hash: Option<TaskHash>,
}

impl Want {
    /// Whether a trace of `identity` ran the same command, on this architecture
    /// or with the same installed dependencies on another.
    fn accepts_identity(&self, identity: &TraceIdentity) -> bool {
        let is_same = |own: &Option<WeakKey>, other: &Option<WeakKey>| {
            own.is_some() && own == other
        };
        is_same(&self.weak, &identity.weak_key)
            || is_same(&self.portable, &identity.portable_key)
    }
}

/// What the plan does with one stored trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Need {
    /// The plan has no use for the trace.
    Nothing,
    /// The trace is a candidate to carry forward for a task that hit the cache.
    Recorded,
    /// The trace is a candidate to judge for a task that missed the cache.
    Judged,
}

/// # Wanted Traces
///
/// The traces the plan needs: for each cacheable task, the traces recorded
/// under its weak key when it missed turbo's cache, and the newest one
/// recorded at its hash when it did not.
#[derive(Debug, Clone, Default)]
pub(super) struct TraceWanted(BTreeMap<TaskKey, Want>);

impl TraceWanted {
    /// Lists what the plan needs of the traces of `tasks`, of which `missed`
    /// missed turbo's cache.
    pub(super) fn list_wanted(
        tasks: &TaskList,
        missed: &BTreeSet<TaskKey>,
    ) -> Self {
        Self(
            tasks
                .iter()
                .filter(|(_, task)| task.cacheable == CachePolicy::Cached)
                .map(|(key, task)| {
                    let basis = task.parts.as_ref().map(TaskBasis::from_parts);
                    let basis = basis.as_ref();
                    let want = Want {
                        weak: basis.map(WeakKey::derive_weak_key),
                        portable: basis.map(WeakKey::derive_portable_key),
                        missed: missed.contains(key),
                        hash: task.hash.clone(),
                    };
                    (key.clone(), want)
                })
                .collect(),
        )
    }

    /// Tells what the plan does with a trace of `identity`.
    pub(super) fn classify(&self, identity: &TraceIdentity) -> Need {
        self.0
            .get(&identity.task)
            .filter(|want| want.accepts_identity(identity))
            .map_or(Need::Nothing, |want| {
                if want.missed {
                    Need::Judged
                } else if identity.task_hash.is_some()
                    && identity.task_hash == want.hash
                {
                    Need::Recorded
                } else {
                    Need::Nothing
                }
            })
    }

    /// Lists the cacheable tasks, whether each missed turbo's cache, in key
    /// order.
    pub(super) fn list_tasks(&self) -> impl Iterator<Item = (&TaskKey, bool)> {
        self.0.iter().map(|(key, want)| (key, want.missed))
    }
}

#[cfg(test)]
mod wanted_tests;

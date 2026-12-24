//! What the stored traces say about the tasks that missed turbo's cache.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::{ReportCount, TaskKey};

use super::changed_trace::ChangedTrace;
use super::failed_candidates::FailedVerdict;
use super::miss::{MissKind, TraceMiss, cut_path};
use super::stored::StoredTrace;

/// How many paths of each kind of miss the findings keep.
const MOST_COMMON_PATHS: usize = 5;

/// # Miss Path
///
/// A path, cut to its first components, and how many missed tasks it blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissPath {
    /// The path or package, cut to its first four components.
    pub path: String,
    /// The number of missed tasks that missed on it.
    pub count: ReportCount,
}

/// # Trace Findings
///
/// What the stored traces say about the tasks that missed turbo's cache.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraceFindings {
    /// The tasks whose trace holds, each with that trace.
    pub matched: BTreeMap<TaskKey, StoredTrace>,
    /// Why each of the other missed tasks has no trace that holds, with the
    /// path or package that differs.
    pub missed: BTreeMap<TaskKey, TraceMiss>,
    /// The tasks in `missed` with a trace that only changed files keep from
    /// holding, each with the trace that the fewest changed paths do.
    pub changed: BTreeMap<TaskKey, ChangedTrace>,
    /// The traces of tasks that hit turbo's cache under the hash they were
    /// recorded at, which stay valid for the commit.
    pub refreshed: Vec<StoredTrace>,
}

impl TraceFindings {
    /// # Count Misses
    ///
    /// Counts the missed tasks by the reason their traces do not hold.
    #[must_use]
    pub fn count_misses(&self) -> BTreeMap<MissKind, ReportCount> {
        self.missed
            .values()
            .fold(BTreeMap::new(), |mut counts, miss| {
                let count = counts.entry(miss.kind).or_insert(ReportCount(0));
                *count = ReportCount(count.0.saturating_add(1));
                counts
            })
    }

    /// # Count Miss Paths
    ///
    /// Counts, for each kind of miss, the tasks that missed on each path, cut
    /// to its first  components. At most  paths are kept for
    /// each kind, the most common first. A miss without a path is left out.
    #[must_use]
    pub fn count_miss_paths(&self) -> BTreeMap<MissKind, Vec<MissPath>> {
        let mut counted = self
            .missed
            .values()
            .filter(|miss| !miss.detail.is_empty())
            .fold(BTreeMap::new(), |mut counts, miss| {
                let count = counts
                    .entry((miss.kind, cut_path(&miss.detail)))
                    .or_insert(0_u32);
                *count = count.saturating_add(1);
                counts
            })
            .into_iter()
            .collect::<Vec<_>>();
        counted.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        counted.into_iter().fold(
            BTreeMap::new(),
            |mut kinds, ((kind, path), count)| {
                let paths: &mut Vec<_> = kinds.entry(kind).or_default();
                if paths.len() < MOST_COMMON_PATHS {
                    paths.push(MissPath {
                        path,
                        count: ReportCount(count),
                    });
                }
                kinds
            },
        )
    }

    /// # Describe Misses
    ///
    /// Words why the missed tasks run: a line with the count of each kind of
    /// miss, then a line for each kind that has paths, naming the most common
    /// ones. Empty when no task missed.
    #[must_use]
    pub fn describe_misses(&self) -> Vec<String> {
        let counts = self
            .count_misses()
            .into_iter()
            .map(|(kind, count)| format!("{kind} {count}"))
            .collect::<Vec<_>>();
        let why = (!counts.is_empty())
            .then(|| format!("traces: misses: {}", counts.join(", ")));
        let blockers =
            self.count_miss_paths().into_iter().map(|(kind, paths)| {
                let paths = paths
                    .iter()
                    .map(|found| format!("{} {}", found.path, found.count))
                    .collect::<Vec<_>>();
                format!("traces: {kind}: {}", paths.join(", "))
            });
        why.into_iter().chain(blockers).collect()
    }

    /// # Accept Unaffected Tasks
    ///
    /// Counts the traces of `tasks` as holding although paths they read
    /// changed, because something else knows that the tasks are unaffected. A
    /// task that has no such trace stays as it is.
    #[must_use]
    pub fn accept_unaffected(mut self, tasks: &BTreeSet<TaskKey>) -> Self {
        let (held, changed): (BTreeMap<_, _>, BTreeMap<_, _>) =
            std::mem::take(&mut self.changed)
                .into_iter()
                .partition(|(task, _)| tasks.contains(task));
        self.missed.retain(|task, _| !held.contains_key(task));
        let held = held.into_iter().map(|(task, found)| (task, found.trace));
        self.matched.extend(held);
        Self { changed, ..self }
    }

    /// # Count Considered Tasks
    ///
    /// Counts the missed tasks the findings judge.
    #[must_use]
    pub fn count_considered(&self) -> ReportCount {
        ReportCount::from(self.matched.len().saturating_add(self.missed.len()))
    }
}

impl TraceFindings {
    /// Adds a refreshed trace when there is one.
    pub(super) fn with_refreshed(mut self, trace: Option<StoredTrace>) -> Self {
        self.refreshed.extend(trace);
        self
    }

    /// Records the verdict on a missed task: the trace that holds, or why none
    /// does.
    pub(super) fn with_verdict(
        mut self,
        key: &TaskKey,
        verdict: Result<StoredTrace, FailedVerdict>,
    ) -> Self {
        match verdict {
            Ok(trace) => {
                self.matched.insert(key.clone(), trace);
            }
            Err(FailedVerdict { miss, closest }) => {
                self.missed.insert(key.clone(), miss);
                let closest = closest.map(|found| (key.clone(), found));
                self.changed.extend(closest);
            }
        }
        self
    }
}

#[cfg(test)]
mod findings_tests;

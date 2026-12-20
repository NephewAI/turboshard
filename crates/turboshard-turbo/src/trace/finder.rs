//! Finds, for the tasks that missed turbo's cache, the recorded traces that
//! still hold at the current commit.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::{CachePolicy, TaskKey, TaskList, WorkspaceLayout};

use super::format::Trace;
use super::head::HeadView;
use super::key::{TaskBasis, WeakKey};
use super::lock::LockClosures;
use super::manifest::MANIFEST_FILE;
use super::matching::{MatchContext, MissKind, TraceMatcher};
use super::resolution::PackageResolution;

/// The path of the lockfile the traces are matched against.
const LOCKFILE: &str = "pnpm-lock.yaml";

/// # Trace Findings
///
/// What the stored traces say about the tasks that missed turbo's cache.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraceFindings {
    /// The tasks whose trace holds, each with that trace.
    pub matched: BTreeMap<TaskKey, Trace>,
    /// Why each of the other missed tasks has no trace that holds.
    pub missed: BTreeMap<TaskKey, MissKind>,
    /// The traces of tasks that hit turbo's cache under the hash they were
    /// recorded at, which stay valid for the commit.
    pub refreshed: Vec<Trace>,
}

impl TraceFindings {
    /// # Count Misses
    ///
    /// Counts the missed tasks by the reason their traces do not hold.
    #[must_use]
    pub fn count_misses(&self) -> BTreeMap<MissKind, usize> {
        self.missed.values().fold(BTreeMap::new(), |mut counts, kind| {
            let count = counts.entry(*kind).or_insert(0usize);
            *count = count.saturating_add(1);
            counts
        })
    }

    /// # Count Considered Tasks
    ///
    /// Counts the missed tasks the findings judge.
    #[must_use]
    pub fn count_considered(&self) -> usize {
        self.matched.len().saturating_add(self.missed.len())
    }
}

/// # Trace Finder
///
/// Judges the stored traces of each task against the current commit. The
/// commit's files come from a head view and its packages from the lockfile, so
/// nothing needs installing.
#[derive(Debug)]
pub struct TraceFinder<'a, Head: HeadView> {
    /// The commit's files.
    head: &'a Head,
    /// The packages of the repository.
    layout: &'a WorkspaceLayout,
    /// The lockfile, or `None` when the commit has none that parses.
    lock: Option<LockClosures>,
}

impl<'a, Head: HeadView> TraceFinder<'a, Head> {
    /// # Open Trace Finder
    ///
    /// Reads the lockfile from `head`; a commit without one still matches the
    /// traces of tasks that loaded no package.
    pub fn open_finder(head: &'a Head, layout: &'a WorkspaceLayout) -> Self {
        let lock = head
            .read_text(LOCKFILE)
            .and_then(|text| LockClosures::parse_lockfile(&text).ok());
        Self { head, layout, lock }
    }

    /// # Find Traces
    ///
    /// Judges every task of `tasks` against `candidates`, which are ordered
    /// newest first. A task whose hash missed the cache gets the first
    /// candidate that holds; a task whose hash hit keeps the candidates that
    /// were recorded at that hash.
    #[must_use]
    pub fn find_traces(
        &self,
        tasks: &TaskList,
        missed: &BTreeSet<TaskKey>,
        candidates: &[Trace],
    ) -> TraceFindings {
        let mut installed: BTreeMap<_, Option<BTreeSet<PackageResolution>>> =
            BTreeMap::new();
        tasks
            .iter()
            .filter(|(_, task)| task.cacheable == CachePolicy::Cached)
            .fold(TraceFindings::default(), |mut found, (key, task)| {
                let weak = task.parts.as_ref().map(|parts| {
                    WeakKey::derive_weak_key(&TaskBasis {
                        definition: parts.definition.clone(),
                    })
                });
                let own: Vec<&Trace> = weak
                    .iter()
                    .flat_map(|weak| {
                        candidates.iter().filter(move |trace| {
                            trace.identity.task == *key
                                && trace.identity.weak_key.as_ref()
                                    == Some(weak)
                        })
                    })
                    .collect();
                if !missed.contains(key) {
                    found.refreshed.extend(
                        own.into_iter()
                            .filter(|trace| {
                                trace.identity.task_hash.is_some()
                                    && trace.identity.task_hash == task.hash
                            })
                            .take(1)
                            .cloned(),
                    );
                    return found;
                }
                let dirs = self.layout.list_closure_dirs(&key.package);
                let installed = installed
                    .entry(key.package.clone())
                    .or_insert_with(|| self.find_installed(&dirs))
                    .as_ref();
                let own_manifest = self
                    .layout
                    .dirs
                    .get(&key.package)
                    .map_or_else(String::new, |dir| {
                        super::ignored::join_child(dir, MANIFEST_FILE)
                    });
                let context = MatchContext {
                    own_manifest: &own_manifest,
                    installed,
                };
                let matcher = TraceMatcher::new(self.head);
                let verdicts: Vec<_> = own
                    .iter()
                    .map(|trace| (*trace, matcher.check_trace(trace, &context)))
                    .collect();
                match verdicts.iter().find(|(_, verdict)| verdict.is_ok()) {
                    Some((trace, _)) => {
                        found.matched.insert(key.clone(), (*trace).clone());
                    }
                    None => {
                        let kind = verdicts
                            .into_iter()
                            .find_map(|(_, verdict)| verdict.err())
                            .map_or(MissKind::NoCandidate, |miss| miss.kind);
                        found.missed.insert(key.clone(), kind);
                    }
                }
                found
            })
    }

    /// Lists what the lockfile installs for the directories, or `None` when
    /// there is no lockfile.
    fn find_installed(
        &self,
        dirs: &[&str],
    ) -> Option<BTreeSet<PackageResolution>> {
        self.lock
            .as_ref()
            .map(|lock| lock.find_installed(self.head, dirs))
    }
}

//! Finds, for the tasks that missed turbo's cache, the recorded traces that
//! still hold at the current commit.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::{
    CachePolicy, PackageName, TaskKey, TaskList, WorkspaceLayout,
};

use super::candidates::TaskCandidates;
use super::findings::TraceFindings;
use super::format::Trace;
use super::head::HeadView;
use super::ignored::join_child;
use super::lock::LockClosures;
use super::manifest::MANIFEST_FILE;
use super::matching::{MatchContext, TraceMatcher};
use super::miss::{MissKind, TraceMiss};
use super::resolution::PackageResolution;

/// The path of the lockfile the traces are matched against.
const LOCKFILE: &str = "pnpm-lock.yaml";

/// What the lockfile installs for each package, found once per package.
#[derive(Debug, Default)]
struct InstalledByPackage(BTreeMap<PackageName, InstalledPackages>);

/// The package versions a lockfile installs, or `None` without a lockfile.
#[derive(Debug, Clone)]
struct InstalledPackages(Option<BTreeSet<PackageResolution>>);

/// A candidate trace and whether it holds.
struct Judged<'t> {
    /// The candidate.
    trace: &'t Trace,
    /// Whether it holds, or what differs.
    verdict: Result<(), TraceMiss>,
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
    /// newest first. A task in `missed` gets the first candidate that holds;
    /// a task that hit the cache keeps the candidate that was recorded at that
    /// hash.
    #[must_use]
    pub fn find_traces(
        &self,
        tasks: &TaskList,
        missed: &BTreeSet<TaskKey>,
        candidates: &[Trace],
    ) -> TraceFindings {
        let mut installed = InstalledByPackage::default();
        tasks
            .iter()
            .filter(|(_, task)| task.cacheable == CachePolicy::Cached)
            .fold(TraceFindings::default(), |found, (key, task)| {
                let own =
                    TaskCandidates::list_candidates(key, task, candidates);
                if missed.contains(key) {
                    self.judge_missed(found, key, &own.0, &mut installed)
                } else {
                    found.with_refreshed(own.pick_recorded_at(task))
                }
            })
    }

    /// Judges a task that missed the cache: the first candidate that holds
    /// matches it, and otherwise the newest candidate's miss says why not.
    fn judge_missed(
        &self,
        found: TraceFindings,
        key: &TaskKey,
        own: &[&Trace],
        installed: &mut InstalledByPackage,
    ) -> TraceFindings {
        let own_manifest = self
            .layout
            .dirs
            .get(&key.package)
            .map_or_else(String::new, |dir| join_child(dir, MANIFEST_FILE));
        let installed = installed.find_for(self, &key.package);
        let context = MatchContext {
            own_manifest: &own_manifest,
            installed: installed.0.as_ref(),
        };
        let matcher = TraceMatcher::new(self.head);
        let verdicts: Vec<Judged<'_>> = own
            .iter()
            .map(|trace| Judged {
                trace,
                verdict: matcher.check_trace(trace, &context),
            })
            .collect();
        let holding = verdicts
            .iter()
            .find(|judged| judged.verdict.is_ok())
            .map(|judged| judged.trace.clone());
        let kind = verdicts
            .into_iter()
            .find_map(|judged| judged.verdict.err())
            .map_or(MissKind::NoCandidate, |miss| miss.kind);
        found.with_verdict(key, holding.ok_or(kind))
    }
}

impl InstalledByPackage {
    /// Finds what the lockfile installs for the package, the packages it
    /// depends on and the repository root, or `None` when there is no lockfile.
    fn find_for<Head: HeadView>(
        &mut self,
        finder: &TraceFinder<'_, Head>,
        package: &PackageName,
    ) -> InstalledPackages {
        self.0
            .entry(package.clone())
            .or_insert_with(|| {
                // The root's installs, such as test tools, reach every package.
                let dirs: Vec<&str> = finder
                    .layout
                    .list_closure_dirs(package)
                    .into_iter()
                    .chain([""])
                    .collect();
                InstalledPackages(
                    finder
                        .lock
                        .as_ref()
                        .map(|lock| lock.find_installed(finder.head, &dirs)),
                )
            })
            .clone()
    }
}

#[cfg(test)]
mod finder_tests;

//! Checks one decoded trace of a task against the commit, with what its
//! package installs.

use turboshard_plan::{TaskKey, WorkspaceLayout};

use super::commit_links::CommitLinks;
use super::format::Trace;
use super::head::HeadView;
use super::installed::{InstallSource, InstalledByPackage};
use super::lock::LockClosures;
use super::lock_edges::LockEdges;
use super::matching::TraceMatcher;
use super::miss::{MissKind, TraceMiss};
use super::reads::LOCKFILE;
use super::runner_manifest::{ROOT_MANIFEST, RunnerManifest};

/// What the lockfile installs, read once and kept for every task.
#[derive(Debug)]
pub(super) struct CommitChecker {
    /// The lockfile, or `None` when the commit has none that parses.
    lock: Option<LockClosures>,
    /// What the lockfile declares each link leads to.
    edges: Option<LockEdges>,
    /// The root manifest as a script runner uses it, or `None` when the commit
    /// has none that parses.
    manifest: Option<RunnerManifest>,
    /// What the installs of each package are.
    installed: InstalledByPackage,
}

impl CommitChecker {
    /// Reads the lockfile and the root manifest from `head`.
    pub(super) fn read_commit<Head: HeadView>(head: Option<&Head>) -> Self {
        let text = head.and_then(|head| head.read_text(LOCKFILE));
        let lock = text
            .as_deref()
            .and_then(|text| LockClosures::parse_lockfile(text).ok());
        Self {
            edges: text.as_deref().and_then(LockEdges::parse_edges),
            lock,
            manifest: head
                .and_then(|head| head.read_text(ROOT_MANIFEST))
                .and_then(|text| RunnerManifest::parse_manifest(&text)),
            installed: InstalledByPackage::default(),
        }
    }

    /// Fails when the task's script runner read a root manifest that differs
    /// from the commit's in more than its dependency lists.
    fn check_runner(&self, decoded: &Trace) -> Result<(), TraceMiss> {
        let read = decoded.runner_manifest.as_ref();
        (read.is_none() || read == self.manifest.as_ref())
            .then_some(())
            .ok_or_else(|| {
                TraceMiss::about(MissKind::FileChanged, ROOT_MANIFEST)
            })
    }

    /// Fails on a link the lockfile now answers otherwise, or cannot answer
    /// for at all.
    fn check_edges(
        edges: Option<&LockEdges>,
        layout: &WorkspaceLayout,
        decoded: &Trace,
    ) -> Result<(), TraceMiss> {
        match edges {
            Some(edges) => CommitLinks { edges, layout }.check_links(decoded),
            None if decoded.links.is_empty() => Ok(()),
            None => Err(TraceMiss::without_detail(MissKind::Lockfile)),
        }
    }

    /// Checks a decoded trace of `task` against the commit at `head`.
    pub(super) fn check_decoded<Head: HeadView>(
        &mut self,
        head: &Head,
        layout: &WorkspaceLayout,
        task: &TaskKey,
        decoded: &Trace,
    ) -> Result<(), TraceMiss> {
        let source = InstallSource {
            lock: self.lock.as_ref(),
            head,
            layout,
        };
        let installed = self.installed.find_for(&source, &task.package);
        let edges = self.edges.as_ref();
        TraceMatcher::new(head)
            .check_trace(decoded, installed.0.as_deref())
            .and_then(|()| Self::check_edges(edges, layout, decoded))
            .and_then(|()| self.check_runner(decoded))
    }
}

#[cfg(test)]
mod checker_tests;

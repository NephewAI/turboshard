//! Checks one decoded trace of a task against the commit, with what its
//! package installs.

use turboshard_plan::{TaskKey, WorkspaceLayout};

use super::format::Trace;
use super::head::HeadView;
use super::installed::{InstallSource, InstalledByPackage};
use super::lock::LockClosures;
use super::lock_edges::LockEdges;
use super::matching::{MatchContext, TraceMatcher};
use super::miss::{MissKind, TraceMiss};

/// The path of the lockfile the traces are matched against.
const LOCKFILE: &str = "pnpm-lock.yaml";

/// What the lockfile installs, read once and kept for every task.
#[derive(Debug)]
pub(super) struct CommitChecker {
    /// The lockfile, or `None` when the commit has none that parses.
    lock: Option<LockClosures>,
    /// What the lockfile declares each link leads to.
    edges: Option<LockEdges>,
    /// What the installs of each package are.
    installed: InstalledByPackage,
}

impl CommitChecker {
    /// Reads the lockfile from `head`.
    pub(super) fn read_lockfile<Head: HeadView>(head: Option<&Head>) -> Self {
        let text = head.and_then(|head| head.read_text(LOCKFILE));
        let lock = text
            .as_deref()
            .and_then(|text| LockClosures::parse_lockfile(text).ok());
        Self {
            edges: text.as_deref().and_then(LockEdges::parse_edges),
            lock,
            installed: InstalledByPackage::default(),
        }
    }

    /// Fails on a link the lockfile now answers otherwise, or cannot answer
    /// for at all.
    fn check_edges(
        edges: Option<&LockEdges>,
        decoded: &Trace,
    ) -> Result<(), TraceMiss> {
        match edges {
            Some(edges) => edges.check_links(decoded),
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
        let context = MatchContext {
            installed: installed.0.as_deref(),
        };
        let edges = self.edges.as_ref();
        TraceMatcher::new(head)
            .check_trace(decoded, &context)
            .and_then(|()| Self::check_edges(edges, decoded))
    }
}

#[cfg(test)]
mod checker_tests;

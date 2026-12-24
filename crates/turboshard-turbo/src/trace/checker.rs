//! Checks one decoded trace of a task against the commit.

use turboshard_plan::WorkspaceLayout;

use super::candidate_miss::CandidateMiss;
use super::commit_links::CommitLinks;
use super::format::Trace;
use super::head::HeadView;
use super::lock_edges::LockEdges;
use super::matching::TraceMatcher;
use super::miss::{MissKind, TraceMiss};
use super::reads::LOCKFILE;
use super::runner_manifest::{ROOT_MANIFEST, RunnerManifest};

/// What the commit's lockfile and root manifest say, read once for every task.
#[derive(Debug)]
pub(super) struct CommitChecker {
    /// What the lockfile declares each link leads to, or `None` when the commit
    /// has none that parses.
    edges: Option<LockEdges>,
    /// The root manifest as a script runner uses it, or `None` when the commit
    /// has none that parses.
    manifest: Option<RunnerManifest>,
}

impl CommitChecker {
    /// Reads the lockfile and the root manifest from `head`.
    pub(super) fn read_commit<Head: HeadView>(head: Option<&Head>) -> Self {
        let edges = head.and_then(|head| {
            let text = head.read_text(LOCKFILE)?;
            LockEdges::parse_edges(&text, |path| head.read_text(path))
        });
        Self {
            edges,
            manifest: head
                .and_then(|head| head.read_text(ROOT_MANIFEST))
                .and_then(|text| RunnerManifest::parse_manifest(&text)),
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

    /// Checks a decoded trace against the commit at `head`, and then with
    /// `check_outputs`. A miss names the changed paths only when all else
    /// passes.
    pub(super) fn check_decoded<Head: HeadView>(
        &self,
        head: &Head,
        layout: &WorkspaceLayout,
        decoded: &Trace,
        check_outputs: impl Fn() -> Result<(), TraceMiss>,
    ) -> Result<(), CandidateMiss> {
        let check_rest = || {
            Self::check_edges(self.edges.as_ref(), layout, decoded)
                .and_then(|()| self.check_runner(decoded))
                .and_then(|()| check_outputs())
        };
        TraceMatcher::new(head)
            .check_trace(decoded)
            .map_err(|miss| miss.with_check(check_rest))
            .and_then(|()| check_rest().map_err(CandidateMiss::from))
    }
}

#[cfg(test)]
mod checker_tests;

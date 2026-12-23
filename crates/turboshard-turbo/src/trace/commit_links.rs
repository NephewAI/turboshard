//! What a commit says of the links that a trace recorded.

use turboshard_plan::WorkspaceLayout;

use super::format::Trace;
use super::link_read::{LinkBase, LinkRead};
use super::lock_edges::LockEdges;
use super::miss::{MissKind, TraceMiss};

/// The links that an install of a commit makes.
pub(super) struct CommitLinks<'a> {
    /// What the commit's lockfile declares.
    pub(super) edges: &'a LockEdges,
    /// The packages of the commit's workspace.
    pub(super) layout: &'a WorkspaceLayout,
}

impl CommitLinks<'_> {
    /// Fails on a recorded link that the commit answers otherwise.
    pub(super) fn check_links(&self, trace: &Trace) -> Result<(), TraceMiss> {
        trace.links.iter().try_for_each(|link| {
            let now = self.edges.answer_lookup(&link.from, &link.name);
            (now == link.answer && !self.may_hoist_package(link))
                .then_some(())
                .ok_or_else(|| TraceMiss::about(MissKind::Lockfile, &link.name))
        })
    }

    /// Whether pnpm may hoist a package of the workspace under the link's name
    /// instead of the instance that the lockfile's links lead to.
    fn may_hoist_package(&self, link: &LinkRead) -> bool {
        let mut packages = self.layout.dirs.keys();
        link.from == LinkBase::HoistedChoice
            && packages
                .any(|package| package.0.eq_ignore_ascii_case(&link.name))
    }
}

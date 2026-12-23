//! What a commit says of the links that a trace recorded.

use turboshard_plan::{PackageName, WorkspaceLayout};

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
            let now = self.answer_link(&link.from, &link.name);
            (now == link.answer && !self.is_contested(link))
                .then_some(())
                .ok_or_else(|| TraceMiss::about(MissKind::Lockfile, &link.name))
        })
    }

    /// Says what a look for `name` in `from` meets.
    fn answer_link(&self, from: &LinkBase, name: &str) -> Option<String> {
        self.find_package(name)
            .filter(|_| {
                matches!(from, LinkBase::Hoisted | LinkBase::HoistedChoice)
            })
            .and_then(|directory| {
                LinkRead::from_package(name, directory).answer
            })
            .or_else(|| self.edges.answer_lookup(from, name))
    }

    /// The directory of the workspace's package that pnpm hoists as `name`.
    fn find_package(&self, name: &str) -> Option<&str> {
        let directory = self.layout.dirs.get(&PackageName::from(name))?;
        (!directory.is_empty() && !self.edges.hoisted.has_name(name))
            .then_some(directory.as_str())
    }

    /// Whether the workspace has a package with the name of the instance that
    /// the link leads to, so that pnpm may hoist either.
    fn is_contested(&self, link: &LinkRead) -> bool {
        let mut packages = self.layout.dirs.keys();
        link.from == LinkBase::HoistedChoice
            && self.edges.hoisted.has_name(&link.name)
            && packages
                .any(|package| package.0.eq_ignore_ascii_case(&link.name))
    }
}

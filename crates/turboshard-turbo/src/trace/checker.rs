//! Checks one decoded trace of a task against the commit, with what its
//! package installs.

use turboshard_plan::{TaskKey, WorkspaceLayout};

use super::format::Trace;
use super::head::HeadView;
use super::ignored::join_child;
use super::installed::{InstallSource, InstalledByPackage};
use super::lock::LockClosures;
use super::manifest::MANIFEST_FILE;
use super::matching::{MatchContext, TraceMatcher};
use super::miss::TraceMiss;

/// The path of the lockfile the traces are matched against.
const LOCKFILE: &str = "pnpm-lock.yaml";

/// What the lockfile installs, read once and kept for every task.
#[derive(Debug)]
pub(super) struct CommitChecker {
    /// The lockfile, or `None` when the commit has none that parses.
    lock: Option<LockClosures>,
    /// What the installs of each package are.
    installed: InstalledByPackage,
}

impl CommitChecker {
    /// Reads the lockfile from `head`.
    pub(super) fn read_lockfile<Head: HeadView>(head: Option<&Head>) -> Self {
        let lock = head.and_then(|head| {
            head.read_text(LOCKFILE)
                .and_then(|text| LockClosures::parse_lockfile(&text).ok())
        });
        Self {
            lock,
            installed: InstalledByPackage::default(),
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
        let own_manifest = layout
            .dirs
            .get(&task.package)
            .map_or_else(String::new, |dir| join_child(dir, MANIFEST_FILE));
        let source = InstallSource {
            lock: self.lock.as_ref(),
            head,
            layout,
        };
        let installed = self.installed.find_for(&source, &task.package);
        let context = MatchContext {
            own_manifest: &own_manifest,
            installed: installed.0.as_deref(),
        };
        TraceMatcher::new(head).check_trace(decoded, &context)
    }
}

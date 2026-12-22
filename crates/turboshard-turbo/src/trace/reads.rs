//! Checks the files a trace read against the files the commit holds.

use super::format::Trace;
use super::head::HeadView;
use super::manifest::{MANIFEST_FILE, ManifestFingerprint, WORKSPACE_FILE};
use super::matching::MatchContext;
use super::miss::{MissKind, TraceMiss};

/// The lockfile, whose changes reach a task through the packages it loads and
/// so are never a change of a file it read.
const LOCKFILE: &str = "pnpm-lock.yaml";

/// Checks the files of traces against a head view.
pub(super) struct ReadCheck<'a, Head: HeadView> {
    /// The commit's files.
    pub(super) head: &'a Head,
}

impl<Head: HeadView> ReadCheck<'_, Head> {
    /// Fails on a read file that is untracked or has another blob id.
    pub(super) fn check_reads(
        &self,
        trace: &Trace,
        context: &MatchContext<'_>,
    ) -> Result<(), TraceMiss> {
        trace
            .read_files()
            .filter(|(path, _)| *path != LOCKFILE)
            .try_for_each(|(path, blob)| {
                let now = self.head.find_blob(path).ok_or_else(|| {
                    TraceMiss::about(MissKind::UntrackedRead, path)
                })?;
                (now == *blob || self.is_unaffecting(trace, context, path))
                    .then_some(())
                    .ok_or_else(|| {
                        TraceMiss::about(MissKind::FileChanged, path)
                    })
            })
    }

    /// Whether a manifest, other than the task's own, or the workspace file
    /// changed only in ways that do not matter to a reader outside its
    /// package.
    fn is_unaffecting(
        &self,
        trace: &Trace,
        context: &MatchContext<'_>,
        path: &str,
    ) -> bool {
        let is_manifest = path.rsplit('/').next() == Some(MANIFEST_FILE)
            && path != context.own_manifest;
        trace
            .find_manifest(path)
            .filter(|_| is_manifest || path == WORKSPACE_FILE)
            .is_some_and(|was| {
                let current = self.head.read_text(path).and_then(|text| {
                    ManifestFingerprint::read_file(path, &text)
                });
                current.is_some_and(|now| was.is_unaffected_by(&now))
            })
    }
}

//! Checks the files a trace read against the files the commit holds.

use super::format::Trace;
use super::head::HeadView;
use super::miss::{MissKind, TraceMiss};

/// The lockfile, whose changes reach a task through the packages it loads and
/// so are never a change of a file it read.
pub(super) const LOCKFILE: &str = "pnpm-lock.yaml";

/// Checks the files of traces against a head view.
pub(super) struct ReadCheck<'a, Head: HeadView> {
    /// The commit's files.
    pub(super) head: &'a Head,
}

impl<Head: HeadView> ReadCheck<'_, Head> {
    /// Fails on a read file that is untracked or has another blob id.
    pub(super) fn check_reads(&self, trace: &Trace) -> Result<(), TraceMiss> {
        trace
            .read_files()
            .filter(|(path, _)| *path != LOCKFILE)
            .try_for_each(|(path, blob)| {
                let now = self.head.find_blob(path).ok_or_else(|| {
                    TraceMiss::about(MissKind::UntrackedRead, path)
                })?;
                (now == *blob).then_some(()).ok_or_else(|| {
                    TraceMiss::about(MissKind::FileChanged, path)
                })
            })
    }
}

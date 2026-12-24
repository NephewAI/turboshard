//! Checks the files a trace read against the files the commit holds.

use super::candidate_miss::ReadDifference;
use super::format::Trace;
use super::head::HeadView;
use super::miss::MissKind;

/// The lockfile, whose changes reach a task through the packages it loads and
/// so are never a change of a file it read.
pub(super) const LOCKFILE: &str = "pnpm-lock.yaml";

/// Checks the files of traces against a head view.
pub(super) struct ReadCheck<'a, Head: HeadView> {
    /// The commit's files.
    pub(super) head: &'a Head,
}

impl<'a, Head: HeadView> ReadCheck<'a, Head> {
    /// Lists the read files that are untracked or have another blob id.
    pub(super) fn list_changed(
        self,
        trace: &'a Trace,
    ) -> impl Iterator<Item = ReadDifference> + 'a {
        trace
            .read_files()
            .filter(|(path, _)| *path != LOCKFILE)
            .filter_map(move |(path, blob)| match self.head.find_blob(path) {
                Some(now) => (now != *blob).then(|| {
                    ReadDifference::at_path(MissKind::FileChanged, path)
                }),
                None => Some(ReadDifference::of_untracked(path)),
            })
    }
}

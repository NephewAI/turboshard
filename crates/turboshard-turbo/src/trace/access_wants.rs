//! Tells which touches of a path an access log still has a use for.

use super::access::AccessLog;
use super::paths::{PathClass, RepoPath};
use super::probe::AccessKind;

impl AccessLog {
    /// Whether a probe of `class` for `kind` would add anything, so that the
    /// recorder skips the file system for what it has already seen.
    pub(crate) fn wants_probe(
        &self,
        class: &PathClass,
        kind: AccessKind,
    ) -> bool {
        match class {
            PathClass::Dropped
            | PathClass::Resolution(_)
            | PathClass::Link(_) => false,
            PathClass::Repository(path) => self.wants_repository(path, kind),
            PathClass::Outside(path) => self.outside.wants_touch(path, kind),
        }
    }

    /// Whether a probe of a repository path for `kind` would add anything.
    fn wants_repository(&self, path: &RepoPath, kind: AccessKind) -> bool {
        let is_new = !self.absent.contains(&path.0);
        match kind {
            AccessKind::Write | AccessKind::ListTracked => false,
            AccessKind::List => {
                !self.listings.contains_key(path)
                    || self.searched.contains(path)
            }
            AccessKind::LookUp => !self.listings.contains_key(path),
            AccessKind::Observe => is_new && !self.files.contains_key(path),
            AccessKind::Execute => {
                is_new && !self.executables.contains(&path.0)
            }
        }
    }
}

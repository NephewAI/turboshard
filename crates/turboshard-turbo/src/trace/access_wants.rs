//! Tells which touches of a path an access log still has a use for.

use super::access::AccessLog;
use super::paths::PathClass;
use super::probe::AccessKind;

impl AccessLog {
    /// Whether a probe of `class` for `kind` would add anything, so that the
    /// recorder skips the file system for what it has already seen.
    pub(crate) fn wants_probe(
        &self,
        class: &PathClass,
        kind: AccessKind,
    ) -> bool {
        match (class, kind) {
            (
                PathClass::Dropped
                | PathClass::SharedStore
                | PathClass::Resolution(_)
                | PathClass::Link(_),
                _,
            ) => false,
            (PathClass::Repository(path), AccessKind::Write) => {
                !self.written.contains(&path.0)
            }
            (PathClass::Repository(path), AccessKind::List) => {
                !self.listings.contains_key(path)
            }
            (PathClass::Repository(path), AccessKind::ListTracked) => {
                !self.indexed.contains(path)
            }
            (PathClass::Repository(path), AccessKind::Observe) => {
                !self.files.contains_key(path) && !self.absent.contains(&path.0)
            }
            (PathClass::Repository(path), AccessKind::Execute) => {
                !self.executables.contains(&path.0)
                    && !self.absent.contains(&path.0)
            }
            (PathClass::Outside(path), _) => {
                self.outside.wants_touch(path, kind)
            }
        }
    }

    /// Whether a probe of `class` for `kind` has to list the directory it
    /// finds.
    pub(crate) fn wants_listing(
        &self,
        class: &PathClass,
        kind: AccessKind,
    ) -> bool {
        kind == AccessKind::List && self.wants_probe(class, kind)
    }
}

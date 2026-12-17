//! The watch on a platform that has no seccomp user notification, which only
//! says so.

use std::io;
use std::sync::Arc;

use turborepo_process::Command;

use super::paths::PathClassifier;
use super::recorder::SharedLog;

/// Says that this platform cannot watch.
fn explain_unsupported() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "tracing needs Linux on x86_64 or aarch64",
    )
}

/// Fails, because nothing here can adopt orphans.
pub(super) fn adopt_orphans() -> io::Result<()> {
    Err(explain_unsupported())
}

/// Fails, because nothing here can watch a command.
pub(super) fn check_support() -> io::Result<()> {
    Err(explain_unsupported())
}

/// Fails, because nothing here can watch a command.
pub(super) fn start_watching(
    _command: &mut Command,
    _log: SharedLog,
    _classifier: Arc<PathClassifier>,
) -> io::Result<()> {
    Err(explain_unsupported())
}

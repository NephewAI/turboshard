//! When a file or directory came into being.

use std::path::Path;
use std::time::SystemTime;

/// Reads when the entry at `path` was created, without following a link, or
/// gives `None` when the file system does not say. This asks the kernel, as the
/// standard library reads no creation time in a musl build.
#[cfg(target_os = "linux")]
pub(super) fn read_birth_time(path: &Path) -> Option<SystemTime> {
    use rustix::fs::{AtFlags, CWD, StatxFlags, statx};
    use std::time::Duration;

    let flags = AtFlags::SYMLINK_NOFOLLOW;
    let entry = statx(CWD, path, flags, StatxFlags::BTIME).ok()?;
    let known = StatxFlags::from_bits_retain(entry.stx_mask);
    let seconds = u64::try_from(entry.stx_btime.tv_sec).ok()?;
    let since_epoch = Duration::new(seconds, entry.stx_btime.tv_nsec);
    known
        .contains(StatxFlags::BTIME)
        .then(|| SystemTime::UNIX_EPOCH.checked_add(since_epoch))
        .flatten()
}

/// Reads when the entry at `path` was created, without following a link, or
/// gives `None` when the file system does not say.
#[cfg(not(target_os = "linux"))]
pub(super) fn read_birth_time(path: &Path) -> Option<SystemTime> {
    std::fs::symlink_metadata(path)
        .and_then(|meta| meta.created())
        .ok()
}

#[cfg(test)]
mod birth_time_tests;

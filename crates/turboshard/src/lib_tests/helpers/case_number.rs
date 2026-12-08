//! The number that tells one case from another within a process.

use std::sync::atomic::{AtomicUsize, Ordering};

/// How many cases have opened in this process.
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// # Open Case Number
///
/// Returns a number that no other case of this process has had, which keeps
/// the names and path prefixes of concurrent cases apart.
pub(crate) fn open_case_number() -> usize {
    OPENED.fetch_add(1, Ordering::Relaxed)
}

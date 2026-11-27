//! How many generated workspaces a property may run.

use std::sync::atomic::{AtomicUsize, Ordering};

/// How many generated workspaces a property may run.
pub(crate) struct Budget(AtomicUsize);

impl Budget {
    /// A budget of `cases`.
    pub(crate) const fn of(cases: usize) -> Self {
        Self(AtomicUsize::new(cases))
    }

    /// Whether a case may run, spending one.
    pub(crate) fn spend(&self) -> bool {
        let spend = |left: usize| left.checked_sub(1);
        self.0
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, spend)
            .is_ok()
    }
}

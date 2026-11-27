//! How many generated cases a heavy property runs.

use std::sync::atomic::{AtomicUsize, Ordering};

/// A count of cases; the rest of a property's cases return at once.
pub(in crate::commands::plan::tests) struct Budget(AtomicUsize);

impl Budget {
    /// A budget of `cases`.
    pub(in crate::commands::plan::tests) const fn of(cases: usize) -> Self {
        Self(AtomicUsize::new(cases))
    }

    /// Whether a case may run, spending one.
    pub(in crate::commands::plan::tests) fn spend(&self) -> bool {
        self.0
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |left| {
                left.checked_sub(1)
            })
            .is_ok()
    }
}

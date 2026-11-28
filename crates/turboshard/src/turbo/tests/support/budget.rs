use std::sync::atomic::{AtomicUsize, Ordering};

/// How many generated cases a heavy property runs; the rest return at once.
pub(in crate::turbo) struct Budget(AtomicUsize);

impl Budget {
    /// A budget of `cases`.
    pub(in crate::turbo) const fn of(cases: usize) -> Self {
        Self(AtomicUsize::new(cases))
    }

    /// Whether a case may run, spending one.
    pub(in crate::turbo) fn spend(&self) -> bool {
        self.0
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |left| {
                left.checked_sub(1)
            })
            .is_ok()
    }
}

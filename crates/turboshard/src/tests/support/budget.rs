//! The budget that spends a property's cases.

use std::sync::atomic::{AtomicUsize, Ordering};

/// How many cases a property runs; the rest return at once.
#[derive(Debug)]
pub(crate) struct CaseBudget(AtomicUsize);

impl CaseBudget {
    /// Whole plans or runs in generated workspaces, behaving alike.
    pub(crate) const fn with_few_cases() -> Self {
        Self(AtomicUsize::new(3))
    }

    /// Shards or loads, each spawning git or turbo in a generated workspace.
    pub(crate) const fn with_some_cases() -> Self {
        Self(AtomicUsize::new(12))
    }

    /// Cases that only spawn a shell or talk to the mock server.
    pub(crate) const fn with_many_cases() -> Self {
        Self(AtomicUsize::new(100))
    }

    /// Whether a case may run, spending one.
    pub(crate) fn spend_case(&self) -> bool {
        let spend = |left: usize| left.checked_sub(1);
        self.0
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, spend)
            .is_ok()
    }
}

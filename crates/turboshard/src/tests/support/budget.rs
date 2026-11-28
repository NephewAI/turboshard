//! The counts of cases and the budget that spends them.

use std::sync::atomic::{AtomicUsize, Ordering};

/// A number of cases.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cases(usize);

impl Cases {
    /// Whole plans or runs in generated workspaces, behaving alike.
    pub(crate) const FEW: Self = Self(3);
    /// Shards or loads, each spawning git or turbo in a generated workspace.
    pub(crate) const SOME: Self = Self(12);
    /// Graph loads and cache calls in a generated workspace.
    pub(crate) const MANY: Self = Self(24);
    /// Cases that only spawn a shell or talk to the mock server.
    pub(crate) const PLENTY: Self = Self(100);
}

/// How many cases a property runs; the rest return at once.
#[derive(Debug)]
pub(crate) struct Budget(AtomicUsize);

impl Budget {
    /// A budget of `cases`.
    pub(crate) const fn of(cases: Cases) -> Self {
        Self(AtomicUsize::new(cases.0))
    }

    /// Whether a case may run, spending one.
    pub(crate) fn spend(&self) -> bool {
        let spend = |left: usize| left.checked_sub(1);
        self.0
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, spend)
            .is_ok()
    }
}

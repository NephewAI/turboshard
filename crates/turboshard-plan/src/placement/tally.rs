//! The runners each group has been given so far.

use std::collections::BTreeMap;

use crate::names::JobGroup;

/// Runners each group has so far.
#[derive(Default)]
pub(super) struct Tally(BTreeMap<JobGroup, usize>);

impl Tally {
    /// Counts one more runner for the group.
    pub(super) fn add(&mut self, group: &JobGroup) {
        self.0
            .entry(group.clone())
            .and_modify(|n| *n = n.saturating_add(1))
            .or_insert(1);
    }

    /// The group's runners so far.
    pub(super) fn of(&self, group: &JobGroup) -> usize {
        self.0.get(group).copied().unwrap_or(0)
    }
}

//! The runners each class and group has been given so far.

use std::collections::BTreeMap;

use crate::names::JobGroup;
use crate::routing::{Class, PoolIndex};

/// Runners given out so far, by class and by group.
pub(super) struct Tally {
    /// Each class's runners, by the pool they come from.
    by_class: Vec<Vec<PoolIndex>>,
    /// Runners each group has so far.
    by_group: BTreeMap<JobGroup, usize>,
}

impl Tally {
    /// A tally with no runners for this many classes.
    pub(super) fn of(classes: usize) -> Self {
        Self {
            by_class: (0..classes).map(|_| Vec::new()).collect(),
            by_group: BTreeMap::new(),
        }
    }

    /// Gives the class at `at` a runner from `pool`.
    pub(super) fn give(&mut self, at: usize, class: &Class, pool: PoolIndex) {
        if let Some(runners) = self.by_class.get_mut(at) {
            runners.push(pool);
        }
        self.by_group
            .entry(class.group.clone())
            .and_modify(|n| *n = n.saturating_add(1))
            .or_insert(1);
    }

    /// The class's runners so far.
    pub(super) fn class(&self, at: usize) -> Option<usize> {
        self.by_class.get(at).map(Vec::len)
    }

    /// The group's runners so far.
    pub(super) fn group(&self, group: &JobGroup) -> usize {
        self.by_group.get(group).copied().unwrap_or(0)
    }

    /// Each class's runners, by the pool they come from.
    pub(super) fn into_runners(self) -> Vec<Vec<PoolIndex>> {
        self.by_class
    }
}

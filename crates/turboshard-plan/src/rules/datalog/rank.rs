//! The dependents of each task, read from the program's relations.

use std::collections::{BTreeMap, BTreeSet};

use super::{PlanRules, group_pairs};

impl PlanRules {
    /// Maps the position of each task to the positions of the kept tasks that
    /// wait for it, directly or through other tasks.
    pub(crate) fn list_dependents(&self) -> BTreeMap<usize, BTreeSet<usize>> {
        let chain = self.wait_chain.iter();
        group_pairs(chain.map(|(task, prior)| (*prior, *task)))
    }
}

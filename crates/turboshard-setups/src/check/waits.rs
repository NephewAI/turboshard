//! This module holds the waits between setups, which must not form a cycle, and
//! the single order in which exports merge.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::CapName;

/// For each setup, the setups that it waits for.
#[derive(Debug, Default)]
pub(crate) struct SetupWaits(BTreeMap<CapName, BTreeSet<CapName>>);

/// A cycle among setups, listed in the order in which its members wait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SetupCycle(pub(crate) Vec<CapName>);

impl FromIterator<(CapName, BTreeSet<CapName>)> for SetupWaits {
    fn from_iter<I: IntoIterator<Item = (CapName, BTreeSet<CapName>)>>(
        pairs: I,
    ) -> Self {
        Self(pairs.into_iter().collect())
    }
}

impl SetupWaits {
    /// Returns the setups that `capability` waits for, or `None` when it has no
    /// setup.
    pub(crate) fn waits_of(
        &self,
        capability: &CapName,
    ) -> Option<&BTreeSet<CapName>> {
        self.0.get(capability)
    }

    /// Returns the `starts` and every setup that they wait for, leaving out the
    /// `skip` ones.
    pub(crate) fn collect_waited_setups(
        &self,
        starts: impl IntoIterator<Item = CapName>,
        skip: &BTreeSet<CapName>,
    ) -> BTreeSet<CapName> {
        let mut all = BTreeSet::new();
        let mut todo: Vec<CapName> = starts.into_iter().collect();
        while let Some(next) = todo.pop() {
            if !skip.contains(&next) && all.insert(next.clone()) {
                todo.extend(
                    self.waits_of(&next).into_iter().flatten().cloned(),
                );
            }
        }
        all
    }

    /// Orders the setups so that each follows the setups it waits for, breaking
    /// ties by name.
    pub(crate) fn order_setups(&self) -> Result<Vec<CapName>, SetupCycle> {
        let mut left: BTreeSet<&CapName> = self.0.keys().collect();
        let mut order = Vec::new();
        while let Some(next) = left
            .iter()
            .find(|cap| {
                let deps = self.0.get(**cap);
                deps.is_none_or(|w| w.iter().all(|dep| !left.contains(dep)))
            })
            .copied()
        {
            left.remove(next);
            order.push(next.clone());
        }
        if left.is_empty() {
            Ok(order)
        } else {
            Err(self.find_cycle(&left))
        }
    }

    /// Finds a cycle among the setups that could not be ordered.
    fn find_cycle(&self, stuck: &BTreeSet<&CapName>) -> SetupCycle {
        let mut path: Vec<&CapName> = Vec::new();
        let mut at = stuck.iter().next().copied();
        while let Some(cap) = at.filter(|cap| !path.contains(cap)) {
            path.push(cap);
            let deps = self.0.get(cap);
            at = deps.and_then(|w| w.iter().find(|dep| stuck.contains(dep)));
        }
        let start = path.iter().position(|cap| Some(*cap) == at);
        let cycle = path.split_off(start.unwrap_or(0));
        SetupCycle(cycle.into_iter().cloned().collect())
    }
}

impl std::fmt::Display for SetupCycle {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let closed = self.0.iter().chain(self.0.first());
        for (n, cap) in closed.enumerate() {
            if n > 0 {
                out.write_str(" -> ")?;
            }
            write!(out, "{cap}")?;
        }
        Ok(())
    }
}

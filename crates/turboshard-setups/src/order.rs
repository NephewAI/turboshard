//! The order setups wait in: no cycles, and one order to merge exports in.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::CapName;

/// For each setup, the setups it waits for.
pub(crate) type SetupWaits = BTreeMap<CapName, BTreeSet<CapName>>;

/// A cycle among setups, in the order its members wait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SetupCycle(pub(crate) Vec<CapName>);

impl SetupCycle {
    /// The setups ordered so each follows those it waits for; ties by name.
    pub(crate) fn order_setups(
        waits: &SetupWaits,
    ) -> Result<Vec<CapName>, Self> {
        let mut left: BTreeSet<&CapName> = waits.keys().collect();
        let mut order = Vec::new();
        while let Some(next) = left
            .iter()
            .find(|cap| {
                let deps = waits.get(**cap);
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
            Err(Self::find_cycle(waits, &left))
        }
    }

    /// A cycle among the setups that couldn't be ordered.
    fn find_cycle(waits: &SetupWaits, stuck: &BTreeSet<&CapName>) -> Self {
        let mut path: Vec<&CapName> = Vec::new();
        let mut at = stuck.iter().next().copied();
        while let Some(cap) = at.filter(|cap| !path.contains(cap)) {
            path.push(cap);
            let deps = waits.get(cap);
            at = deps.and_then(|w| w.iter().find(|dep| stuck.contains(dep)));
        }
        let start = path.iter().position(|cap| Some(*cap) == at);
        let cycle = path.split_off(start.unwrap_or(0));
        Self(cycle.into_iter().cloned().collect())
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

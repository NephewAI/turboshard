//! The order setups wait in: no cycles, and one order to merge exports in.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::CapName;

/// For each setup, the setups it waits for.
pub(crate) type Waits = BTreeMap<CapName, BTreeSet<CapName>>;

/// A cycle among setups, in the order its members wait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Cycle(pub(crate) Vec<CapName>);

impl Cycle {
    /// The setups in an order where each follows those it waits for; ties by name.
    pub(crate) fn order(waits: &Waits) -> Result<Vec<CapName>, Self> {
        let mut done: Vec<CapName> = Vec::new();
        let mut left: BTreeSet<&CapName> = waits.keys().collect();
        while !left.is_empty() {
            let ready: Option<CapName> = left
                .iter()
                .find(|cap| {
                    waits.get(**cap).is_none_or(|w| {
                        w.iter()
                            .all(|d| done.contains(d) || !waits.contains_key(d))
                    })
                })
                .map(|cap| (*cap).clone());
            let Some(next) = ready else {
                return Err(Self::find(waits, &left));
            };
            left.remove(&next);
            done.push(next);
        }
        Ok(done)
    }

    /// A cycle among the setups that couldn't be ordered.
    fn find(waits: &Waits, stuck: &BTreeSet<&CapName>) -> Self {
        let mut path: Vec<CapName> = Vec::new();
        let mut at = stuck.iter().next().map(|cap| (*cap).clone());
        while let Some(cap) = at {
            if let Some(start) = path.iter().position(|seen| *seen == cap) {
                return Self(path.split_off(start));
            }
            at = waits
                .get(&cap)
                .and_then(|w| w.iter().find(|d| stuck.contains(d)))
                .cloned();
            path.push(cap);
        }
        Self(path)
    }
}

impl std::fmt::Display for Cycle {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for cap in &self.0 {
            write!(out, "{cap} -> ")?;
        }
        match self.0.first() {
            Some(first) => write!(out, "{first}"),
            None => Ok(()),
        }
    }
}

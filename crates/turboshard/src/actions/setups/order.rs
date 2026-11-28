//! The order setups wait in: no cycles, and one order to merge exports in.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::CapName;

/// For each setup, the setups it waits for.
pub(crate) type Waits = BTreeMap<CapName, BTreeSet<CapName>>;

/// A cycle among setups, in the order its members wait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Cycle(pub(crate) Vec<CapName>);

impl Cycle {
    /// The setups ordered so each follows those it waits for; ties by name.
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
        let first = stuck.iter().next().map(|cap| (*cap).clone());
        let next = |cap: &CapName| {
            let dep = waits
                .get(cap)
                .and_then(|w| w.iter().find(|d| stuck.contains(d)));
            dep.cloned()
        };
        let mut path: Vec<CapName> = Vec::new();
        let start = std::iter::successors(first, next).find_map(|cap| {
            let seen = path.iter().position(|earlier| *earlier == cap);
            if seen.is_none() {
                path.push(cap);
            }
            seen
        });
        Self(path.split_off(start.unwrap_or(0)))
    }
}

impl std::fmt::Display for Cycle {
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

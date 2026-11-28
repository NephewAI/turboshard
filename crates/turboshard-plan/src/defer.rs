//! `defer-to`: leave out what the other run already runs, unless needed.

use std::collections::BTreeSet;

use crate::prepared::Prepared;

/// The kept tasks split into those this plan runs and those it leaves out.
pub(crate) struct Deferral {
    /// Positions of the tasks this plan still runs.
    pub(crate) stay: Vec<usize>,
    /// Positions of the tasks left out, which a rescue run covers.
    pub(crate) left: Vec<usize>,
}

impl Deferral {
    /// Leaves out what the other plan runs, unless a staying task needs it.
    pub(crate) fn split(prepared: &Prepared<'_>, kept: &[usize]) -> Self {
        // Reach is transitive: one pass settles what a pulled-back task needs.
        let mut left = Self::covered(prepared, kept);
        let staying = kept.iter().filter(|at| !left.contains(at));
        let needed: BTreeSet<usize> = staying
            .flat_map(|at| prepared.graph.missed_prerequisites(*at))
            .copied()
            .collect();
        left.retain(|at| !needed.contains(at));
        let (left, stay) = kept.iter().partition(|at| left.contains(at));
        Self { stay, left }
    }

    /// Tasks whose id and hash both match one the other plan runs.
    fn covered(prepared: &Prepared<'_>, kept: &[usize]) -> BTreeSet<usize> {
        let Some(other) = &prepared.request.defer_to else {
            return BTreeSet::new();
        };
        let matching = |at: &usize| {
            let node = prepared.graph.node(*at)?;
            Some(other.runs.get(node.id)? == node.task.hash.as_ref()?)
        };
        kept.iter()
            .copied()
            .filter(|at| matching(at) == Some(true))
            .collect()
    }
}

//! `defer-to`: leave out what the other run already runs, unless needed.

use std::collections::BTreeSet;

use crate::prepared::PreparedRequest;

/// The kept tasks split into those this plan runs and those it leaves out.
pub(crate) struct DeferSplit {
    /// Positions of the tasks this plan still runs.
    pub(crate) stay: Vec<usize>,
    /// Positions of the tasks left out, which a rescue run covers.
    pub(crate) left: Vec<usize>,
}

impl DeferSplit {
    /// Leaves out what the other plan runs, unless a staying task needs it.
    pub(crate) fn split_kept(
        prepared: &PreparedRequest<'_>,
        kept: &[usize],
    ) -> Self {
        // Reach is transitive: one pass settles what a pulled-back task needs.
        let covered = Self::covered_by_other(prepared, kept);
        let staying = kept.iter().filter(|at| !covered.contains(at));
        let needed: BTreeSet<usize> = staying
            .flat_map(|at| prepared.graph.missed_prerequisites(*at))
            .copied()
            .collect();
        let (left, stay) = kept
            .iter()
            .partition(|at| covered.contains(at) && !needed.contains(at));
        Self { stay, left }
    }

    /// Tasks whose id and hash both match one the other plan runs.
    fn covered_by_other(
        prepared: &PreparedRequest<'_>,
        kept: &[usize],
    ) -> BTreeSet<usize> {
        let matching = |at: &usize| {
            let node = prepared.graph.node_at(*at)?;
            let other = prepared.request.defer_to.as_ref()?;
            Some(other.runs.get(node.id)? == node.task.hash.as_ref()?)
        };
        kept.iter()
            .copied()
            .filter(|at| matching(at) == Some(true))
            .collect()
    }
}

//! The rules' input facts, read off a prepared request.

mod nodes;

use std::collections::BTreeSet;

use crate::names::CapName;
use crate::pool::Pool;
use crate::prepared::Prepared;
use crate::rules::{CapIx, Facts, PoolIx, TaskIx, Weighed};
use crate::time::Milliseconds;

use nodes::Nodes;

impl Facts {
    /// The facts for the kept tasks of a prepared request.
    pub(crate) fn of(prepared: &Prepared<'_>, kept: &[usize]) -> Self {
        let nodes = Nodes(prepared);
        let limit = Milliseconds::from(
            prepared.request.units.shared_prerequisite_seconds,
        );
        let pools = prepared.request.pools.iter().enumerate();
        Self {
            tasks: kept.iter().map(|at| TaskIx(*at)).collect(),
            tagged: nodes.tagged(),
            pinned: nodes.pinned(),
            missed: nodes.missed(),
            planned: Self::planned(prepared, kept),
            packages: nodes.packages(),
            weights: nodes.weights(),
            threshold: Some(Weighed(limit.0)).filter(|limit| limit.0 > 0),
            hosts: Self::hosts(prepared),
            pools: pools.map(|(at, _)| PoolIx(at)).collect(),
            has: Self::grants(prepared, |pool| pool.has.as_slice()),
            refuses: Self::grants(prepared, |pool| pool.refuses.as_slice()),
        }
    }

    /// Each kept task paired with the kept tasks it must wait for.
    fn planned(
        prepared: &Prepared<'_>,
        kept: &[usize],
    ) -> Vec<(TaskIx, TaskIx)> {
        let stay: BTreeSet<&usize> = kept.iter().collect();
        kept.iter()
            .flat_map(|at| {
                let reach = prepared.graph.missed_prerequisites(*at);
                let planned = reach.iter().filter(|dep| stay.contains(dep));
                planned.map(move |dep| (TaskIx(*at), TaskIx(*dep)))
            })
            .collect()
    }

    /// The capabilities that are hosts.
    fn hosts(prepared: &Prepared<'_>) -> Vec<CapIx> {
        let names = prepared.names.iter().enumerate();
        names
            .filter(|(_, name)| prepared.is_host(name))
            .map(|(at, _)| CapIx(at))
            .collect()
    }

    /// Each pool with the capabilities one of its lists names.
    fn grants(
        prepared: &Prepared<'_>,
        list: impl Fn(&Pool) -> &[CapName],
    ) -> Vec<(PoolIx, CapIx)> {
        let pools = prepared.request.pools.iter().enumerate();
        pools
            .flat_map(|(at, pool)| {
                let caps = list(pool).iter();
                let caps = caps.filter_map(|name| prepared.cap_index(name));
                caps.map(move |cap| (PoolIx(at), CapIx(cap)))
            })
            .collect()
    }
}

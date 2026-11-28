//! The rules' input facts, read off a prepared request.

mod nodes;

use std::collections::BTreeSet;

use crate::names::CapName;
use crate::pool::RunnerPool;
use crate::prepared::PreparedRequest;
use crate::rules::{CapIx, PoolIx, RuleFacts, TaskIx, WeighedMillis};
use crate::time::DurationMillis;

use nodes::NodeFacts;

impl RuleFacts {
    /// The facts for the kept tasks of a prepared request.
    pub(crate) fn from_kept(
        prepared: &PreparedRequest<'_>,
        kept: &[usize],
    ) -> Self {
        let nodes = NodeFacts(prepared);
        let limit = DurationMillis::from(
            prepared.request.units.shared_prerequisite_seconds,
        );
        let pools = prepared.request.pools.iter().enumerate();
        Self {
            tasks: kept.iter().map(|at| TaskIx(*at)).collect(),
            tagged: nodes.tagged_caps(),
            pinned: nodes.pinned_pools(),
            missed: nodes.missed_pairs(),
            planned: Self::planned_pairs(prepared, kept),
            packages: nodes.task_packages(),
            weights: nodes.task_weights(),
            threshold: Some(WeighedMillis(limit.0)).filter(|limit| limit.0 > 0),
            hosts: Self::host_caps(prepared),
            pools: pools.map(|(at, _)| PoolIx(at)).collect(),
            has: Self::pool_grants(prepared, |pool| pool.has.as_slice()),
            refuses: Self::pool_grants(prepared, |pool| {
                pool.refuses.as_slice()
            }),
        }
    }

    /// Each kept task paired with the kept tasks it must wait for.
    fn planned_pairs(
        prepared: &PreparedRequest<'_>,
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
    fn host_caps(prepared: &PreparedRequest<'_>) -> Vec<CapIx> {
        let names = prepared.names.iter().enumerate();
        names
            .filter(|(_, name)| prepared.is_host(name))
            .map(|(at, _)| CapIx(at))
            .collect()
    }

    /// Each pool with the capabilities one of its lists names.
    fn pool_grants(
        prepared: &PreparedRequest<'_>,
        list: impl Fn(&RunnerPool) -> &[CapName],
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

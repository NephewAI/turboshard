//! A request checked and indexed, ready for the planner's steps.

mod check;

use std::collections::BTreeSet;

use crate::capability::CapabilityKind;
use crate::error::PlanError;
use crate::graph::Graph;
use crate::names::{CapName, JobGroup, PoolName};
use crate::pool::Pool;
use crate::request::PlanRequest;

use check::Check;

/// Hosts and setups among a set of needs.
pub(crate) type Split = (BTreeSet<CapName>, BTreeSet<CapName>);

/// A request with its graph built and its names resolved.
pub(crate) struct Prepared<'a> {
    /// The request.
    pub(crate) request: &'a PlanRequest,
    /// The task graph.
    pub(crate) graph: Graph<'a>,
    /// Every capability name, sorted: its index is its position.
    pub(crate) names: Vec<CapName>,
}

impl<'a> Prepared<'a> {
    /// Builds the graph and checks every tag and template.
    pub(crate) fn new(request: &'a PlanRequest) -> Result<Self, PlanError> {
        let graph = Graph::build(request);
        let names = request.capabilities.names();
        let prepared = Self {
            request,
            graph,
            names,
        };
        let check = Check {
            prepared: &prepared,
        };
        check.dependencies()?;
        check.tags()?;
        check.variables()?;
        Ok(prepared)
    }

    /// The index of a capability name.
    pub(crate) fn cap_index(&self, name: &CapName) -> Option<usize> {
        self.names.binary_search(name).ok()
    }

    /// The index of a pool name.
    pub(crate) fn pool_index(&self, name: &PoolName) -> Option<usize> {
        self.request
            .pools
            .iter()
            .position(|pool| pool.name == *name)
    }

    /// Whether a capability is a host.
    pub(crate) fn is_host(&self, name: &CapName) -> bool {
        self.request.capabilities.kind(name) == Some(CapabilityKind::Host)
    }

    /// The job groups of the profile's pools, in order of first appearance.
    pub(crate) fn groups(&self) -> Vec<JobGroup> {
        let pools = &self.request.pools;
        let first = |at: &usize, pool: &Pool| {
            pools.iter().position(|other| other.group == pool.group)
                == Some(*at)
        };
        let firsts = pools.iter().enumerate();
        let firsts = firsts.filter(|(at, pool)| first(at, pool));
        firsts.map(|(_, pool)| pool.group.clone()).collect()
    }

    /// The setup capabilities among a set of needs, and the hosts.
    pub(crate) fn split(&self, needs: &BTreeSet<CapName>) -> Split {
        needs.iter().cloned().partition(|name| self.is_host(name))
    }
}

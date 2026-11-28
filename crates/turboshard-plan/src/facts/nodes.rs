//! The graph's nodes read as facts, one relation per method.

use std::collections::BTreeMap;

use crate::graph::GraphNode;
use crate::prepared::PreparedRequest;
use crate::rules::{CapIx, PackageIx, PoolIx, TaskIx, WeighedMillis};
use crate::tag::TaskTag;
use crate::task::ScriptPresence;

/// A prepared request's task graph, read node by node.
pub(super) struct NodeFacts<'p, 'a>(pub(super) &'p PreparedRequest<'a>);

impl<'p, 'a> NodeFacts<'p, 'a> {
    /// Every node with its task index.
    fn iter_nodes(&self) -> impl Iterator<Item = (TaskIx, &'p GraphNode<'a>)> {
        let nodes = self.0.graph.nodes.iter().enumerate();
        nodes.map(|(at, node)| (TaskIx(at), node))
    }

    /// Every tag of every node, with the node's task index.
    fn iter_tags(&self) -> impl Iterator<Item = (TaskIx, &'p TaskTag)> {
        self.iter_nodes().flat_map(|(task, node)| {
            node.task.all_tags().map(move |tag| (task, tag))
        })
    }

    /// The capabilities the tags name.
    pub(super) fn tagged_caps(&self) -> Vec<(TaskIx, CapIx)> {
        let named = self.iter_tags().filter_map(|(task, tag)| match tag {
            TaskTag::Needs(name) => Some((task, self.0.cap_index(name)?)),
            TaskTag::Pool(_) | TaskTag::Env(_) | TaskTag::Other(_) => None,
        });
        named.map(|(task, cap)| (task, CapIx(cap))).collect()
    }

    /// The pools the tags name.
    pub(super) fn pinned_pools(&self) -> Vec<(TaskIx, PoolIx)> {
        let named = self.iter_tags().filter_map(|(task, tag)| match tag {
            TaskTag::Pool(name) => Some((task, self.0.pool_index(name)?)),
            TaskTag::Needs(_) | TaskTag::Env(_) | TaskTag::Other(_) => None,
        });
        named.map(|(task, pool)| (task, PoolIx(pool))).collect()
    }

    /// Each task with the dependencies the cache misses.
    pub(super) fn missed_pairs(&self) -> Vec<(TaskIx, TaskIx)> {
        self.iter_nodes()
            .flat_map(|(task, node)| {
                let missed = node.deps.iter().filter(|dep| {
                    self.0.graph.node_at(**dep).is_some_and(|dep| dep.missed)
                });
                missed.map(move |dep| (task, TaskIx(*dep)))
            })
            .collect()
    }

    /// Each task with its package, numbered in order of first appearance.
    pub(super) fn task_packages(&self) -> Vec<(TaskIx, PackageIx)> {
        let numbered =
            self.iter_nodes()
                .scan(BTreeMap::new(), |seen, (task, node)| {
                    let next = PackageIx(seen.len());
                    Some((task, *seen.entry(&node.id.package).or_insert(next)))
                });
        numbered.collect()
    }

    /// The planned duration of each task that has a script.
    pub(super) fn task_weights(&self) -> Vec<(TaskIx, WeighedMillis)> {
        let scripted = self
            .iter_nodes()
            .filter(|(_, node)| node.task.script == ScriptPresence::Present);
        scripted
            .map(|(task, node)| (task, WeighedMillis(node.weight.duration.0)))
            .collect()
    }
}

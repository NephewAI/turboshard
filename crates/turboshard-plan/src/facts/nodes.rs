//! The graph's nodes read as facts, one relation per method.

use std::collections::BTreeMap;

use crate::graph::Node;
use crate::prepared::Prepared;
use crate::rules::{CapIx, PackageIx, PoolIx, TaskIx, Weighed};
use crate::tag::Tag;
use crate::task::Script;

/// A prepared request's task graph, read node by node.
pub(super) struct Nodes<'p, 'a>(pub(super) &'p Prepared<'a>);

impl<'p, 'a> Nodes<'p, 'a> {
    /// Every node with its task index.
    fn iter(&self) -> impl Iterator<Item = (TaskIx, &'p Node<'a>)> {
        let nodes = self.0.graph.nodes.iter().enumerate();
        nodes.map(|(at, node)| (TaskIx(at), node))
    }

    /// Every tag of every node, with the node's task index.
    fn tags(&self) -> impl Iterator<Item = (TaskIx, &'p Tag)> {
        self.iter().flat_map(|(task, node)| {
            node.task.all_tags().map(move |tag| (task, tag))
        })
    }

    /// The capabilities the tags name.
    pub(super) fn tagged(&self) -> Vec<(TaskIx, CapIx)> {
        let named = self.tags().filter_map(|(task, tag)| match tag {
            Tag::Needs(name) => Some((task, self.0.cap_index(name)?)),
            Tag::Pool(_) | Tag::Env(_) | Tag::Other(_) => None,
        });
        named.map(|(task, cap)| (task, CapIx(cap))).collect()
    }

    /// The pools the tags name.
    pub(super) fn pinned(&self) -> Vec<(TaskIx, PoolIx)> {
        let named = self.tags().filter_map(|(task, tag)| match tag {
            Tag::Pool(name) => Some((task, self.0.pool_index(name)?)),
            Tag::Needs(_) | Tag::Env(_) | Tag::Other(_) => None,
        });
        named.map(|(task, pool)| (task, PoolIx(pool))).collect()
    }

    /// Each task with the dependencies the cache misses.
    pub(super) fn missed(&self) -> Vec<(TaskIx, TaskIx)> {
        self.iter()
            .flat_map(|(task, node)| {
                let missed = node.deps.iter().filter(|dep| {
                    self.0.graph.node(**dep).is_some_and(|dep| dep.missed)
                });
                missed.map(move |dep| (task, TaskIx(*dep)))
            })
            .collect()
    }

    /// Each task with its package, numbered in order of first appearance.
    pub(super) fn packages(&self) -> Vec<(TaskIx, PackageIx)> {
        let numbered =
            self.iter().scan(BTreeMap::new(), |seen, (task, node)| {
                let next = PackageIx(seen.len());
                Some((task, *seen.entry(&node.id.package).or_insert(next)))
            });
        numbered.collect()
    }

    /// The planned duration of each task that has a script.
    pub(super) fn weights(&self) -> Vec<(TaskIx, Weighed)> {
        let scripted = self
            .iter()
            .filter(|(_, node)| node.task.script == Script::Present);
        scripted
            .map(|(task, node)| (task, Weighed(node.weight.duration.0)))
            .collect()
    }
}

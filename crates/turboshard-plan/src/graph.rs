//! The task graph as the planner walks it: deps, cache standing, weights.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};

use crate::cache::{CacheState, Force};
use crate::request::PlanRequest;
use crate::task::{Cacheable, Script, Task, TaskKey};
use crate::weigh::{Weigher, Weight};

/// A task with what the planner derived for it.
pub(crate) struct Node<'a> {
    /// The task's id.
    pub(crate) id: &'a TaskKey,
    /// The task as given.
    pub(crate) task: &'a Task,
    /// Positions of its dependencies, sorted, that the graph has.
    pub(crate) deps: Vec<usize>,
    /// How it stands with the cache.
    pub(crate) standing: CacheState,
    /// Whether it has to run: anything but a hit, and all when forced.
    pub(crate) missed: bool,
    /// What it is planned at.
    pub(crate) weight: Weight,
    /// The missed tasks its dependencies lead to, found on first use.
    prerequisites: OnceCell<BTreeSet<usize>>,
}

/// Every task of a request, as nodes sorted by id.
pub(crate) struct Graph<'a> {
    /// The nodes.
    pub(crate) nodes: Vec<Node<'a>>,
}

/// What building a node reads besides the task.
struct Builder<'a> {
    /// The request.
    request: &'a PlanRequest,
    /// Each task's position.
    positions: BTreeMap<&'a TaskKey, usize>,
    /// Weighs tasks.
    weigher: Weigher<'a>,
}

impl<'a> Builder<'a> {
    /// The node of the task at a position.
    fn node(&self, at: usize, id: &'a TaskKey, task: &'a Task) -> Node<'a> {
        let standing = Graph::standing(self.request, task);
        let deps = task.deps.iter().filter_map(|dep| self.positions.get(dep));
        let deps: BTreeSet<usize> =
            deps.copied().filter(|dep| *dep != at).collect();
        Node {
            id,
            task,
            deps: deps.into_iter().collect(),
            standing,
            missed: standing != CacheState::Hit
                || self.request.force == Force::On,
            weight: self.weigher.weigh(id, task),
            prerequisites: OnceCell::new(),
        }
    }
}

impl<'a> Graph<'a> {
    /// Derives deps, standing and weights.
    pub(crate) fn build(request: &'a PlanRequest) -> Self {
        let tasks = &request.tasks;
        let builder = Builder {
            request,
            positions: tasks
                .keys()
                .enumerate()
                .map(|(at, id)| (id, at))
                .collect(),
            weigher: Weigher::new(tasks, &request.durations, &request.weights),
        };
        let nodes = tasks.iter().enumerate();
        Self {
            nodes: nodes
                .map(|(at, (id, task))| builder.node(at, id, task))
                .collect(),
        }
    }

    /// What the cache says about the task's hash; uncacheable tasks never hit.
    fn standing(request: &PlanRequest, task: &Task) -> CacheState {
        let answer = task.hash.as_ref().map(|hash| request.cache.get(hash));
        match (task.cacheable, answer) {
            (Cacheable::Cached, Some(Some(CacheState::Hit))) => CacheState::Hit,
            (Cacheable::Uncached, _)
            | (Cacheable::Cached, Some(Some(CacheState::Miss))) => {
                CacheState::Miss
            }
            (Cacheable::Cached, _) => CacheState::Unknown,
        }
    }

    /// The node at a position.
    pub(crate) fn node(&self, at: usize) -> Option<&Node<'a>> {
        self.nodes.get(at)
    }

    /// Whether the task at this position has a script.
    pub(crate) fn scripted(&self, at: usize) -> bool {
        self.node(at)
            .is_some_and(|node| node.task.script == Script::Present)
    }

    /// The tasks that must run first: dependencies reached through misses.
    pub(crate) fn missed_prerequisites(&self, at: usize) -> &BTreeSet<usize> {
        static NONE: BTreeSet<usize> = BTreeSet::new();
        let node = self.node(at);
        node.map_or(&NONE, |node| {
            node.prerequisites.get_or_init(|| self.reach(at))
        })
    }

    /// Walks the dependencies of a task through the missed ones.
    fn reach(&self, start: usize) -> BTreeSet<usize> {
        let mut reached = BTreeSet::new();
        let mut stack = vec![start];
        while let Some(at) = stack.pop() {
            let deps = self.node(at).into_iter().flat_map(|node| &node.deps);
            for dep in deps {
                let missed = self.node(*dep).is_some_and(|dep| dep.missed);
                if missed && reached.insert(*dep) {
                    stack.push(*dep);
                }
            }
        }
        reached.remove(&start);
        reached
    }
}

#[cfg(test)]
mod tests;

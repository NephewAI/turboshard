//! The task graph as the planner walks it: deps, cache standing, weights.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};

use crate::cache::{CacheForce, CacheState};
use crate::request::PlanRequest;
use crate::task::{CachePolicy, ScriptPresence, TaskKey, TurboTask};
use crate::weigh::{TaskWeigher, TaskWeight};

/// A task with what the planner derived for it.
pub(crate) struct GraphNode<'a> {
    /// The task's id.
    pub(crate) id: &'a TaskKey,
    /// The task as given.
    pub(crate) task: &'a TurboTask,
    /// Positions of its dependencies, sorted, that the graph has.
    pub(crate) deps: Vec<usize>,
    /// How it stands with the cache.
    pub(crate) standing: CacheState,
    /// Whether it has to run: anything but a hit, and all when forced.
    pub(crate) missed: bool,
    /// What it is planned at.
    pub(crate) weight: TaskWeight,
    /// The missed tasks its dependencies lead to, found on first use.
    prerequisites: OnceCell<BTreeSet<usize>>,
}

/// Every task of a request, as nodes sorted by id.
pub(crate) struct TaskGraph<'a> {
    /// The nodes.
    pub(crate) nodes: Vec<GraphNode<'a>>,
}

/// What building a node reads besides the task.
struct NodeBuilder<'a> {
    /// The request.
    request: &'a PlanRequest,
    /// Each task's position.
    positions: BTreeMap<&'a TaskKey, usize>,
    /// Weighs tasks.
    weigher: TaskWeigher<'a>,
}

impl<'a> NodeBuilder<'a> {
    /// The node of the task at a position.
    fn build_node(
        &self,
        at: usize,
        id: &'a TaskKey,
        task: &'a TurboTask,
    ) -> GraphNode<'a> {
        let standing = TaskGraph::cache_standing(self.request, task);
        let deps = task.deps.iter().filter_map(|dep| self.positions.get(dep));
        let deps: BTreeSet<usize> =
            deps.copied().filter(|dep| *dep != at).collect();
        GraphNode {
            id,
            task,
            deps: deps.into_iter().collect(),
            standing,
            missed: standing != CacheState::Hit
                || self.request.force == CacheForce::On,
            weight: self.weigher.weigh_task(id, task),
            prerequisites: OnceCell::new(),
        }
    }
}

impl<'a> TaskGraph<'a> {
    /// Derives deps, standing and weights.
    pub(crate) fn build_graph(request: &'a PlanRequest) -> Self {
        let tasks = &request.tasks;
        let builder = NodeBuilder {
            request,
            positions: tasks
                .keys()
                .enumerate()
                .map(|(at, id)| (id, at))
                .collect(),
            weigher: TaskWeigher::new(
                tasks,
                &request.durations,
                &request.weights,
            ),
        };
        let nodes = tasks.iter().enumerate();
        Self {
            nodes: nodes
                .map(|(at, (id, task))| builder.build_node(at, id, task))
                .collect(),
        }
    }

    /// What the cache says about the task's hash; uncacheable tasks never hit.
    fn cache_standing(request: &PlanRequest, task: &TurboTask) -> CacheState {
        let answer = task.hash.as_ref().map(|hash| request.cache.get(hash));
        match (task.cacheable, answer) {
            (CachePolicy::Cached, Some(Some(CacheState::Hit))) => {
                CacheState::Hit
            }
            (CachePolicy::Uncached, _)
            | (CachePolicy::Cached, Some(Some(CacheState::Miss))) => {
                CacheState::Miss
            }
            (CachePolicy::Cached, _) => CacheState::Unknown,
        }
    }

    /// The node at a position.
    pub(crate) fn node_at(&self, at: usize) -> Option<&GraphNode<'a>> {
        self.nodes.get(at)
    }

    /// Whether the task at this position has a script.
    pub(crate) fn is_scripted(&self, at: usize) -> bool {
        self.node_at(at)
            .is_some_and(|node| node.task.script == ScriptPresence::Present)
    }

    /// The tasks that must run first: dependencies reached through misses.
    pub(crate) fn missed_prerequisites(&self, at: usize) -> &BTreeSet<usize> {
        static NONE: BTreeSet<usize> = BTreeSet::new();
        let node = self.node_at(at);
        node.map_or(&NONE, |node| {
            node.prerequisites.get_or_init(|| self.walk_missed(at))
        })
    }

    /// Walks the dependencies of a task through the missed ones.
    fn walk_missed(&self, start: usize) -> BTreeSet<usize> {
        let mut reached = BTreeSet::new();
        let mut stack = vec![start];
        while let Some(at) = stack.pop() {
            let deps = self.node_at(at).into_iter().flat_map(|node| &node.deps);
            for dep in deps {
                let missed = self.node_at(*dep).is_some_and(|dep| dep.missed);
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

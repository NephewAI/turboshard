//! A generated task graph, and the order in which turbo's engine releases its
//! tasks.

use std::sync::Arc;

use bolero_generator::{TypeGenerator, produce};
use tokio::sync::mpsc;
use turborepo_engine::{Building, Engine, ExecutionOptions, TaskInfo};
use turboshard_plan::{MatrixEntry, TaskKey, TaskPromotion};

use super::ExportingSetups;
use crate::lib_tests::helpers::build_timed_entry;
use crate::scheduler::ShardScheduler;

/// One task of a generated graph.
#[derive(Debug, Clone, TypeGenerator)]
struct DagNode {
    /// The task's rank in seconds.
    #[generator(0..20u32)]
    rank: u32,
    /// Whether the task is promoted.
    promoted: bool,
    /// A bit mask where bit `n` makes the task depend on task `n`, when that
    /// task comes earlier.
    links: u8,
}

/// A generated task graph.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct TaskDag {
    /// The tasks, where each one depends on earlier ones only.
    #[generator(produce::<Vec<_>>().with().len(1usize..=8))]
    nodes: Vec<DagNode>,
}

impl TaskDag {
    /// Builds a graph of independent tasks from their ranks and whether each
    /// is promoted.
    pub(crate) fn from_independent(tasks: &[(u32, bool)]) -> Self {
        let nodes = tasks.iter().map(|(rank, promoted)| DagNode {
            rank: *rank,
            promoted: *promoted,
            links: 0,
        });
        Self {
            nodes: nodes.collect(),
        }
    }

    /// Returns the key of task `at`.
    fn build_task_key_at(at: usize) -> TaskKey {
        TaskKey {
            package: format!("p{at}").into(),
            task: "build".into(),
        }
    }

    /// Returns the indices of the tasks that task `at` waits for.
    fn find_dependencies_of(&self, at: usize) -> Vec<usize> {
        let node = self.nodes.get(at);
        [1u8, 2, 4, 8, 16, 32, 64, 128]
            .iter()
            .take(at)
            .enumerate()
            .filter(|(_, bit)| node.is_some_and(|node| node.links & **bit != 0))
            .map(|(dep, _)| dep)
            .collect()
    }

    /// Builds turbo's engine for the graph.
    fn build_engine(&self) -> Arc<Engine<turborepo_engine::Built, TaskInfo>> {
        let mut engine: Engine<Building, TaskInfo> = Engine::new();
        (0..self.nodes.len()).for_each(|at| {
            let id =
                turborepo_task_id::TaskId::from(&Self::build_task_key_at(at));
            let index = engine.get_index(&id);
            engine.add_definition(id.clone(), TaskInfo::default());
            let deps = self.find_dependencies_of(at);
            for dep in &deps {
                let dependency =
                    engine.get_index(&turborepo_task_id::TaskId::from(
                        &Self::build_task_key_at(*dep),
                    ));
                engine.task_graph_mut().add_edge(index, dependency, ());
            }
            if deps.is_empty() {
                engine.connect_to_root(&id);
            }
        });
        Arc::new(engine.seal())
    }

    /// Builds the shard entry that lists the tasks with their ranks and
    /// promotions.
    fn build_entry(&self) -> MatrixEntry {
        let timed: Vec<(TaskKey, u32)> = self
            .nodes
            .iter()
            .enumerate()
            .map(|(at, node)| (Self::build_task_key_at(at), node.rank))
            .collect();
        let mut entry = build_timed_entry(&timed);
        let tasks = entry.tasks.iter_mut();
        tasks.zip(&self.nodes).for_each(|(task, node)| {
            task.promotion = TaskPromotion::from(node.promoted);
        });
        entry
    }

    /// Runs the graph at `concurrency` and returns the order in which the tasks
    /// were released.
    pub(crate) async fn run_at_concurrency(
        &self,
        concurrency: usize,
    ) -> Vec<usize> {
        let entry = self.build_entry();
        let scheduler =
            ShardScheduler::new(&entry, Arc::new(ExportingSetups), None);
        let options = ExecutionOptions::new(false, concurrency)
            .with_scheduler(Arc::new(scheduler));
        let (tx, mut rx) = mpsc::channel(16);
        let execution = tokio::spawn(self.build_engine().execute(options, tx));
        let mut visited = Vec::new();
        while let Some(message) = rx.recv().await {
            let name = message.info.package().to_owned();
            visited.push(
                (0..self.nodes.len())
                    .find(|at| format!("p{at}") == name)
                    .unwrap_or(0),
            );
            message.callback.send(Ok(())).ok();
        }
        execution.await.ok();
        visited
    }

    /// Reports whether every released task was ready and no ready task was
    /// promoted over it or, when both were promoted alike, had a higher rank.
    pub(crate) fn is_well_ordered(&self, order: &[usize]) -> bool {
        let rank = |at: usize| {
            self.nodes
                .get(at)
                .map_or((false, 0), |node| (node.promoted, node.rank))
        };
        let mut done: Vec<usize> = Vec::new();
        order.iter().all(|pick| {
            let ready = |at: &usize| {
                !done.contains(at)
                    && self
                        .find_dependencies_of(*at)
                        .iter()
                        .all(|d| done.contains(d))
            };
            let highest = (0..self.nodes.len())
                .filter(ready)
                .all(|other| rank(other) <= rank(*pick));
            let picked = ready(pick) && highest;
            done.extend(picked.then_some(*pick));
            picked
        }) && order.len() == self.nodes.len()
    }
}

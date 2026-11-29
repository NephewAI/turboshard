//! A generated task graph and the order the engine runs it in.

use std::sync::Arc;

use bolero_generator::{TypeGenerator, produce};
use tokio::sync::mpsc;
use turborepo_engine::{Building, Engine, ExecutionOptions, TaskInfo};
use turboshard_plan::TaskKey;

use super::recorder::ScheduleRecorder;
use crate::order::{BasePath, ShortestFirst};
use crate::tests::support::MatrixEntries;

/// One task of a generated graph.
#[derive(Debug, Clone, TypeGenerator)]
struct DagNode {
    /// Its planned seconds.
    #[generator(0..20u32)]
    seconds: u32,
    /// Bit `n` makes it depend on task `n`, when that comes earlier.
    links: u8,
}

/// A generated task graph.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct TaskDag {
    /// The tasks; each depends on earlier ones only.
    #[generator(produce::<Vec<_>>().with().len(1usize..=8))]
    nodes: Vec<DagNode>,
}

impl TaskDag {
    /// The id of task `at`.
    fn id(at: usize) -> TaskKey {
        TaskKey {
            package: format!("p{at}").into(),
            task: "build".into(),
        }
    }

    /// The tasks task `at` waits for.
    fn deps(&self, at: usize) -> Vec<usize> {
        let node = self.nodes.get(at);
        [1u8, 2, 4, 8, 16, 32, 64, 128]
            .iter()
            .take(at)
            .enumerate()
            .filter(|(_, bit)| node.is_some_and(|node| node.links & **bit != 0))
            .map(|(dep, _)| dep)
            .collect()
    }

    /// The engine for the graph.
    fn engine(&self) -> Arc<Engine<turborepo_engine::Built, TaskInfo>> {
        let mut engine: Engine<Building, TaskInfo> = Engine::new();
        for at in 0..self.nodes.len() {
            let id = Self::id(at).to_task_id();
            let index = engine.get_index(&id);
            engine.add_definition(id.clone(), TaskInfo::default());
            let deps = self.deps(at);
            for dep in &deps {
                let dependency = engine.get_index(&Self::id(*dep).to_task_id());
                engine.task_graph_mut().add_edge(index, dependency, ());
            }
            if deps.is_empty() {
                engine.connect_to_root(&id);
            }
        }
        Arc::new(engine.seal())
    }

    /// Runs at `concurrency` and returns the order tasks were released in.
    pub(super) async fn order(&self, concurrency: usize) -> Vec<usize> {
        let timed: Vec<(TaskKey, u32)> = self
            .nodes
            .iter()
            .enumerate()
            .map(|(at, node)| (Self::id(at), node.seconds))
            .collect();
        let entry = MatrixEntries::timed(&timed);
        let scheduler = ShortestFirst::new(
            &entry,
            Arc::new(ScheduleRecorder::default()),
            BasePath::default(),
        );
        let options = ExecutionOptions::new(false, concurrency)
            .with_scheduler(Arc::new(scheduler));
        let (tx, mut rx) = mpsc::channel(16);
        let execution = tokio::spawn(self.engine().execute(options, tx));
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

    /// Whether every pick was ready and no ready task had fewer seconds.
    pub(super) fn well_ordered(&self, order: &[usize]) -> bool {
        let seconds =
            |at: usize| self.nodes.get(at).map_or(0, |node| node.seconds);
        let mut done: Vec<usize> = Vec::new();
        for pick in order {
            let ready = |at: &usize| {
                !done.contains(at)
                    && self.deps(*at).iter().all(|d| done.contains(d))
            };
            if !ready(pick) {
                return false;
            }
            if (0..self.nodes.len())
                .filter(ready)
                .any(|other| seconds(other) < seconds(*pick))
            {
                return false;
            }
            done.push(*pick);
        }
        order.len() == self.nodes.len()
    }
}

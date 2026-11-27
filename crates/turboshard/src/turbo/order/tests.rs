//! Properties of the scheduler's order, gates and environment.

use std::collections::BTreeMap;
use std::sync::Mutex;

use bolero::check;
use bolero_generator::{TypeGenerator, produce};
use tokio::sync::mpsc;
use turborepo_engine::{Building, Engine, ExecutionOptions, TaskInfo};
use turboshard_plan::{Flag, MatrixTask, Seconds};

use super::*;
use crate::readiness::{EnvValue, Waiting};
use crate::turbo::support::{Block, Entries};

/// One task of a generated graph.
#[derive(Debug, Clone, TypeGenerator)]
struct Node {
    /// Its planned seconds.
    #[generator(0..20u32)]
    seconds: u32,
    /// Bit `n` makes it depend on task `n`, when that comes earlier.
    links: u8,
}

/// A generated task graph.
#[derive(Debug, Clone, TypeGenerator)]
struct Dag {
    /// The tasks; each depends on earlier ones only, so the graph has no cycle.
    #[generator(produce::<Vec<_>>().with().len(1usize..=8))]
    nodes: Vec<Node>,
}

impl Dag {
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

    /// Runs the graph at `concurrency` and returns the order the engine released tasks in.
    async fn order(&self, concurrency: usize) -> Vec<usize> {
        let timed: Vec<(TaskKey, u32)> = self
            .nodes
            .iter()
            .enumerate()
            .map(|(at, node)| (Self::id(at), node.seconds))
            .collect();
        let entry = Entries::timed(&timed);
        let scheduler = ShortestFirst::new(
            &entry,
            Arc::new(Recorder::default()),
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
    fn well_ordered(&self, order: &[usize]) -> bool {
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

/// Records what each gate asked for, and exports one variable.
#[derive(Default)]
struct Recorder {
    /// The needs of each wait, in order.
    asked: Mutex<Vec<BTreeSet<CapName>>>,
}

impl Readiness for Recorder {
    fn wait(&self, needs: &BTreeSet<CapName>) -> Waiting {
        self.asked
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(needs.clone());
        let mut exports = Exports::default();
        exports
            .env
            .insert(EnvVar::from("A"), EnvValue::from("export"));
        Box::pin(async move { Ok(exports) })
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_next_task_is_ready_and_nothing_ready_sorts_before_it() {
    check!().with_type::<Dag>().for_each(|dag| {
        let order = Block::on(dag.order(1));
        assert!(dag.well_ordered(&order), "{order:?}");
    });
}

/// Whether a layer of the environment sets the variable `A`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum Layer {
    /// It does not.
    Absent,
    /// It does.
    Present,
}

/// Which layers of the environment set the variable `A`.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct Layers {
    /// The shard-level environment.
    shard: Layer,
    /// The setups' exports.
    export: Layer,
    /// The task's overlay.
    overlay: Layer,
}

impl Layers {
    /// The task the layers are set up for.
    fn task() -> TaskKey {
        TaskKey {
            package: "p".into(),
            task: "build".into(),
        }
    }

    /// An entry whose shard env and task overlay follow the layers.
    fn entry(self) -> MatrixEntry {
        let task = Self::task();
        let name = EnvVar::from("A");
        let mut entry = Entries::timed(&[(task.clone(), 1)]);
        if self.shard == Layer::Present {
            entry.env.insert(name.clone(), Rendered::from("shard"));
        }
        if self.overlay == Layer::Present {
            let env = BTreeMap::from([(name, Rendered::from("overlay"))]);
            let overlay = MatrixTask {
                seconds: Seconds(1),
                hash: None,
                env,
            };
            entry.tasks.insert(task, overlay);
        }
        let on = if self.export == Layer::Present {
            Flag::On
        } else {
            Flag::Off
        };
        entry.needs.insert(CapName::from("db"), on);
        entry
    }

    /// What the scheduler hands the task as `A`, after its gate has opened.
    fn given(self) -> Option<String> {
        let recorder = Arc::new(Recorder::default());
        let scheduler =
            ShortestFirst::new(&self.entry(), recorder, BasePath::default());
        let needs = BTreeSet::from([CapName::from("db")]);
        let task = Self::task();
        scheduler
            .set_needs(&TaskNeeds(BTreeMap::from([(task.clone(), needs)])));
        let id = task.to_task_id();
        if let Gate::Wait(gate) = scheduler.gate(&id) {
            futures::executor::block_on(gate).ok()?;
        }
        let env = scheduler.env(&id);
        env.into_iter()
            .rfind(|(name, _)| name == "A")
            .map(|(_, value)| value)
    }

    /// What `A` should be: the overlay over an export over the shard's.
    fn expected(self) -> Option<&'static str> {
        let layers = [
            (self.overlay, "overlay"),
            (self.export, "export"),
            (self.shard, "shard"),
        ];
        let set = layers
            .into_iter()
            .find(|(layer, _)| *layer == Layer::Present);
        set.map(|(_, value)| value)
    }
}

#[test]
fn an_overlay_beats_an_export_which_beats_the_shard_environment() {
    check!()
        .exhaustive()
        .with_type::<Layers>()
        .for_each(|layers| {
            assert_eq!(layers.given().as_deref(), layers.expected());
        });
}

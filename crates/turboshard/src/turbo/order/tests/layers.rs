//! Which layers of the environment set a variable.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bolero_generator::TypeGenerator;
use turborepo_engine::{Gate, Scheduler};
use turboshard_plan::{
    CapName, EnvVar, Flag, MatrixEntry, MatrixTask, Rendered, Seconds, TaskKey,
};

use super::recorder::Recorder;
use crate::environment::VarValue;
use crate::turbo::order::{BasePath, ShortestFirst, TaskNeeds};
use crate::turbo::tests::support::Entries;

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
pub(super) struct Layers {
    /// The shard-level environment.
    shard: Layer,
    /// The setups' exports.
    export: Layer,
    /// The task's overlay.
    overlay: Layer,
    /// The `PATH` the shard started with.
    base: Layer,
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

    /// The variables the scheduler hands the task, after its gate opened.
    fn env(self) -> Vec<(String, String)> {
        let recorder = Arc::new(Recorder::default());
        let scheduler =
            ShortestFirst::new(&self.entry(), recorder, self.base_path());
        let needs = BTreeSet::from([CapName::from("db")]);
        let task = Self::task();
        scheduler
            .set_needs(&TaskNeeds(BTreeMap::from([(task.clone(), needs)])));
        let id = task.to_task_id();
        if let Gate::Wait(gate) = scheduler.gate(&id) {
            futures::executor::block_on(gate).ok();
        }
        scheduler.env(&id)
    }

    /// What the scheduler hands the task as `A`.
    pub(super) fn given(self) -> Option<String> {
        let env = self.env();
        env.into_iter()
            .rfind(|(name, _)| name == "A")
            .map(|(_, value)| value)
    }

    /// What the scheduler hands the task as `PATH`.
    pub(super) fn path(self) -> Option<String> {
        let env = self.env();
        env.into_iter()
            .rfind(|(name, _)| name == "PATH")
            .map(|(_, value)| value)
    }

    /// The base `PATH` the layers start with.
    fn base_path(self) -> BasePath {
        let base =
            (self.base == Layer::Present).then(|| VarValue::from("/base"));
        BasePath(base)
    }

    /// What `PATH` should be: the exported directory first, then the base.
    pub(super) fn expected_path(self) -> Option<&'static str> {
        match (self.export, self.base) {
            (Layer::Absent, _) => None,
            (Layer::Present, Layer::Absent) => Some("/exported"),
            (Layer::Present, Layer::Present) => Some("/exported:/base"),
        }
    }

    /// What `A` should be: the overlay over an export over the shard's.
    pub(super) fn expected(self) -> Option<&'static str> {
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

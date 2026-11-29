//! Which layers of the environment set a variable.

mod expected;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bolero_generator::TypeGenerator;
use turborepo_engine::{Gate, Scheduler};
use turboshard_plan::{
    CapFlag, CapName, DurationSeconds, EnvVar, MatrixEntry, MatrixTask,
    Rendered, TaskKey,
};

use super::recorder::ScheduleRecorder;
use crate::order::{BasePath, ShortestFirst, TaskNeeds};
use crate::tests::support::MatrixEntries;

/// Whether a layer of the environment sets the variable `A`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum LayerSpec {
    /// It does not.
    Absent,
    /// It does.
    Present,
}

/// Which layers of the environment set the variable `A`.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) struct LayerCases {
    /// The shard-level environment.
    shard: LayerSpec,
    /// The setups' exports.
    export: LayerSpec,
    /// The task's overlay.
    overlay: LayerSpec,
    /// The `PATH` the shard started with.
    base: LayerSpec,
}

impl LayerCases {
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
        let mut entry = MatrixEntries::timed(&[(task.clone(), 1)]);
        if self.shard == LayerSpec::Present {
            entry.env.insert(name.clone(), Rendered::from("shard"));
        }
        if self.overlay == LayerSpec::Present {
            let env = BTreeMap::from([(name, Rendered::from("overlay"))]);
            let overlay = MatrixTask {
                seconds: DurationSeconds(1),
                hash: None,
                env,
            };
            entry.tasks.insert(task, overlay);
        }
        let on = if self.export == LayerSpec::Present {
            CapFlag::On
        } else {
            CapFlag::Off
        };
        entry.needs.insert(CapName::from("db"), on);
        entry
    }

    /// The variables the scheduler hands the task, after its gate opened.
    fn env(self) -> Vec<(String, String)> {
        let recorder = Arc::new(ScheduleRecorder::default());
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
            (self.base == LayerSpec::Present).then(|| String::from("/base"));
        BasePath(base)
    }
}

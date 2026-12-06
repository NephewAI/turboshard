//! Which layers of the environment set a variable.

mod layer_expectations;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use bolero_generator::TypeGenerator;
use turborepo_engine::{Gate, Scheduler};
use turboshard_plan::{
    CapFlag, CapName, EnvVar, MatrixEntry, MatrixTask, Rendered, TaskKey,
};

use super::recorder::ScheduleRecorder;
use crate::scheduler::{InheritedPath, ShardScheduler, TaskNeeds};
use crate::tests::support::build_timed_entry;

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
    fn make_layer_task_key() -> TaskKey {
        TaskKey {
            package: "p".into(),
            task: "build".into(),
        }
    }

    /// An entry whose shard env and task overlay follow the layers.
    fn build_layer_entry(self) -> MatrixEntry {
        let task = Self::make_layer_task_key();
        let name = EnvVar::from("A");
        let mut entry = build_timed_entry(&[(task.clone(), 1)]);
        if self.shard == LayerSpec::Present {
            entry.env.insert(name.clone(), Rendered::from("shard"));
        }
        if self.overlay == LayerSpec::Present {
            let env = BTreeMap::from([(name, Rendered::from("overlay"))]);
            entry.tasks = vec![MatrixTask {
                id: task,
                seconds: Duration::from_secs(1),
                hash: None,
                env,
            }];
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
    fn read_scheduled_env(self) -> Vec<(String, String)> {
        let recorder = Arc::new(ScheduleRecorder::default());
        let scheduler = ShardScheduler::new(
            &self.build_layer_entry(),
            recorder,
            self.inherited_path(),
        );
        let needs = BTreeSet::from([CapName::from("db")]);
        let task = Self::make_layer_task_key();
        scheduler
            .set_needs(&TaskNeeds(BTreeMap::from([(task.clone(), needs)])));
        let id = turborepo_task_id::TaskId::from(&task);
        if let Gate::Wait(gate) = scheduler.gate(&id) {
            futures::executor::block_on(gate).ok();
        }
        scheduler.env(&id)
    }

    /// What the scheduler hands the task as `A`.
    pub(super) fn read_scheduled_a_value(self) -> Option<String> {
        let env = self.read_scheduled_env();
        env.into_iter()
            .rfind(|(name, _)| name == "A")
            .map(|(_, value)| value)
    }

    /// What the scheduler hands the task as `PATH`.
    pub(super) fn read_scheduled_path_value(self) -> Option<String> {
        let env = self.read_scheduled_env();
        env.into_iter()
            .rfind(|(name, _)| name == "PATH")
            .map(|(_, value)| value)
    }

    /// The base `PATH` the layers start with.
    fn inherited_path(self) -> InheritedPath {
        let base =
            (self.base == LayerSpec::Present).then(|| String::from("/base"));
        InheritedPath(base)
    }
}

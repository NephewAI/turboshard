//! The generated layers of the task environment, and the environment the
//! scheduler hands a task.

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
use crate::lib_tests::helpers::workspace_runs::build_timed_entry;
use crate::scheduler::{ShardScheduler, TaskNeeds};

/// Whether a layer of the environment sets the variable `A`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum LayerSpec {
    /// The layer does not set it.
    Absent,
    /// The layer sets it.
    Present,
}

/// Which layers of the environment set the variable `A`.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) struct LayerCases {
    /// The shard-level environment layer.
    shard: LayerSpec,
    /// The layer of the setups' exports.
    export: LayerSpec,
    /// The task's own overlay layer.
    overlay: LayerSpec,
    /// The layer for the `PATH` that the shard started with.
    base: LayerSpec,
}

impl LayerCases {
    /// Returns the key of the task that the layers are set up for.
    fn make_layer_task_key() -> TaskKey {
        TaskKey {
            package: "p".into(),
            task: "build".into(),
        }
    }

    /// Builds a matrix entry whose shard environment and task overlay follow
    /// the layers.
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

    /// Returns the variables that the scheduler hands the task after its gate
    /// opened.
    pub(crate) fn read_scheduled_env(self) -> Vec<(String, String)> {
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

    /// Returns the base `PATH` that the layers start with.
    fn inherited_path(self) -> Option<String> {
        let present = self.base == LayerSpec::Present;
        present.then(|| String::from("/base"))
    }
}

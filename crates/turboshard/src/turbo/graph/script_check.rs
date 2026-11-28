//! Whether a task runs a script.

use turborepo_repository::{
    native_tasks::NativeTaskExecution, package_graph::PackageTaskContext,
};
use turborepo_types::TaskCommandOverride;
use turboshard_plan::ScriptPresence;

use super::reading::Reading;

/// The same test the dry run's `command` field makes.
pub(super) struct ScriptCheck<'a, 'r>(&'a Reading<'a, 'r>);

impl<'a, 'r> ScriptCheck<'a, 'r> {
    /// A check of one task.
    pub(super) const fn new(reading: &'a Reading<'a, 'r>) -> Self {
        Self(reading)
    }

    /// Whether the task has a script.
    pub(super) fn script(&self) -> ScriptPresence {
        let reading = self.0;
        let context: Option<PackageTaskContext<'_>> = reading
            .reader
            .run
            .pkg_dep_graph()
            .package_task_context(&reading.package);
        let native = context.and_then(|context| {
            context.native_tasks().get(&reading.id.task).map(|native| {
                !matches!(native.execution(), NativeTaskExecution::Aggregate(_))
                    && native.display().is_some()
            })
        });
        let scripted = match &reading.definition.command {
            Some(TaskCommandOverride::Argv(_)) => true,
            Some(TaskCommandOverride::OptOut) => false,
            None => native.unwrap_or(false),
        };
        if scripted {
            ScriptPresence::Present
        } else {
            ScriptPresence::Absent
        }
    }
}

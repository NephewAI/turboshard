//! The planner's id for a task in turbo's query layer.

use turborepo_query_api::QueryTaskId;
use turboshard_plan::{PackageName, TaskKey, TaskName};

/// The planner's id for turbo's.
pub(super) fn to_task_key(id: &QueryTaskId) -> TaskKey {
    TaskKey {
        package: PackageName::from(id.package.as_str()),
        task: TaskName::from(id.task.as_str()),
    }
}

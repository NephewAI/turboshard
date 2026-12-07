//! Turbo's run for the config's tasks, built in process.

use turborepo_query_api::QueryTaskId;
use turboshard_plan::{PackageName, TaskKey, TaskName};

mod loaded;
mod options;
mod reader;
mod scope;
mod task;
mod walk;

pub use self::loaded::LoadedGraph;
pub use self::options::{LoadOptions, PackageManagerCheck};
pub use self::task::TaskGraph;
pub use self::walk::GraphWalk;

#[cfg(test)]
mod tests;

/// The planner's id for turbo's; a `From` would break the orphan rule.
pub(crate) fn to_task_key(id: &QueryTaskId) -> TaskKey {
    TaskKey {
        package: PackageName::from(id.package.as_str()),
        task: TaskName::from(id.task.as_str()),
    }
}

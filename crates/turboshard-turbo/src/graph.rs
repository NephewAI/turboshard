//! Loads turbo's run for the configured tasks in process and exposes it as a
//! task graph.

use turborepo_query_api::QueryTaskId;
use turboshard_plan::{PackageName, TaskKey, TaskName};

mod loaded;
mod options;
mod outside_inputs;
mod reader;
mod scope;
mod task;
mod turbo_parts;
mod walk;
mod workspace;

pub use self::loaded::LoadedGraph;
pub use self::options::LoadOptions;
pub use self::task::TaskGraph;
pub(crate) use self::turbo_parts::TurboParts;
pub use self::walk::GraphWalk;

#[cfg(test)]
mod graph_tests;

/// Converts turbo's task id into the planner's `TaskKey`.
pub(crate) fn to_task_key(id: &QueryTaskId) -> TaskKey {
    TaskKey {
        package: PackageName::from(id.package.as_str()),
        task: TaskName::from(id.task.as_str()),
    }
}

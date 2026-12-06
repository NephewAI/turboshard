//! Turbo's run for the config's tasks, built in process.

use turborepo_query_api::QueryTaskId;
use turboshard_plan::{PackageName, TaskKey, TaskName};

mod graph_error;
mod graph_walk;
mod load_options;
mod loaded_graph;
mod package_manager_check;
mod run_reader;
mod run_scope;
mod task_graph;

pub use self::graph_error::GraphError;
pub use self::graph_walk::GraphWalk;
pub use self::load_options::LoadOptions;
pub use self::loaded_graph::LoadedGraph;
pub use self::package_manager_check::PackageManagerCheck;
pub use self::task_graph::TaskGraph;

#[cfg(test)]
mod tests;

/// The planner's id for turbo's; a `From` would break the orphan rule.
pub(crate) fn to_task_key(id: &QueryTaskId) -> TaskKey {
    TaskKey {
        package: PackageName::from(id.package.as_str()),
        task: TaskName::from(id.task.as_str()),
    }
}

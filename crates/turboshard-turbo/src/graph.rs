//! Turbo's run for the config's tasks, built in process.

mod definition;
mod error;
mod load_options;
mod loaded;
mod package_dirs;
mod package_manager_check;
mod reader;
mod requested_task;
mod scope;
mod task_key;
mod tasks;
mod walk;

pub use self::error::GraphError;
pub use self::load_options::LoadOptions;
pub use self::loaded::LoadedGraph;
pub use self::package_dirs::PackageDirs;
pub use self::package_manager_check::PackageManagerCheck;
pub use self::tasks::TaskGraph;
pub use self::walk::GraphWalk;

#[cfg(test)]
mod tests;

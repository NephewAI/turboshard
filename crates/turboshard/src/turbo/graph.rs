//! Turbo's run for the config's tasks, built in process.

mod definition;
mod error;
mod load_options;
mod loaded;
mod package_dirs;
mod package_manager_check;
mod reader;
mod requested_task;
mod said;
mod scope;
mod task_key;
mod tasks;
mod walk;

pub use self::error::GraphError;
pub use self::load_options::LoadOptions;
pub use self::loaded::Loaded;
pub use self::package_dirs::{PackageDir, PackageDirs};
pub use self::package_manager_check::PackageManagerCheck;
pub use self::requested_task::RequestedTask;
pub use self::said::Said;
pub use self::tasks::Graph;
pub use self::walk::Walk;

#[cfg(test)]
mod tests;

//! turboshard: plans and runs Turborepo shards on GitHub Actions.

pub mod actions;
pub mod commands;
pub mod config;
mod entry;
pub mod environment;
pub mod logging;
pub mod readiness;
#[cfg(test)]
mod tests;
pub mod turbo;

pub use entry::Entry;
pub use environment::Environment;
pub use logging::Logging;

/// The global allocator, as in turbo; main.rs may hold no statics.
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

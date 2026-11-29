//! turboshard: plans and runs Turborepo shards on GitHub Actions.

pub mod actions;
pub mod commands;
mod entry;
pub mod environment;
pub mod logging;
#[cfg(test)]
mod tests;

pub use entry::ProcessEntry;
pub use environment::ProcessEnvironment;
pub use logging::LoggingSetup;

/// The global allocator, as in turbo; main.rs may hold no statics.
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

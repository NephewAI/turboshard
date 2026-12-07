//! turboshard: plans and runs Turborepo shards on GitHub Actions.

mod application;
mod commands;
mod diagnostic_report;
mod environment;
mod github;
mod logging;
#[cfg(test)]
mod tests;

pub use application::ActionApplication;
pub use commands::{JobCount, PlanInputs, VarLines};
pub use environment::{ActionInputs, ProcessEnvironment};
pub use github::ApiUrl;
pub use logging::LoggingSetup;

/// The global allocator, as in turbo; main.rs may hold no statics.
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

//! The turboshard library: the GitHub Action that plans Turborepo tasks into
//! shards and runs them.

mod application;
mod commands;
mod diagnostic_report;
mod environment;
mod github;
#[cfg(test)]
mod lib_tests;
mod logging;

pub use application::ActionApplication;
pub use commands::{JobCount, PlanInputs, VarLines};
pub use environment::{ActionInputs, ProcessEnvironment};
pub use github::ApiUrl;
pub use logging::LoggingSetup;

/// The global allocator, mimalloc, which matches turbo's own choice; the binary
/// file may hold no statics.
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

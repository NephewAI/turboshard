//! Runs one matrix entry in process: turbo's run for exactly its tasks.

mod error;
mod exit;
mod options;
mod outcome;
mod parity;
mod run;
mod signals;

pub use error::ShardError;
pub use exit::ShardExit;
pub use options::ShardOptions;
pub use outcome::ShardOutcome;
pub use parity::HashParity;
pub use run::ShardRunner;
pub use signals::ShardSignals;

#[cfg(test)]
mod tests;

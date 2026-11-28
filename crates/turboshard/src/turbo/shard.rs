//! Runs one matrix entry in process: turbo's run for exactly its tasks.

mod error;
mod exit;
mod options;
mod outcome;
mod parity;
mod run;

pub use error::{Abbreviated, ShardError};
pub use exit::ShardExit;
pub use options::{ForceMode, ShardOptions};
pub use outcome::ShardOutcome;
pub use parity::{HashMismatch, Parity};
pub use run::Shard;

#[cfg(test)]
mod tests;

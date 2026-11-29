//! Runs one matrix entry in process: turbo's run for exactly its tasks.

mod error;
mod exit;
mod options;
mod outcome;
mod parity;
mod run;

pub use error::{Abbreviated, ShardError};
pub use exit::ShardExit;
pub use options::ShardOptions;
pub use outcome::ShardOutcome;
pub use parity::Parity;
pub use run::Shard;

#[cfg(test)]
mod tests;

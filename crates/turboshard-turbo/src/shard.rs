//! Runs one matrix entry in process: turbo's run for exactly its tasks.

mod hash_parity;
mod shard_error;
mod shard_exit;
mod shard_options;
mod shard_outcome;
mod shard_signals;
mod shard_turbo_run;

pub use hash_parity::HashParity;
pub use shard_error::ShardError;
pub use shard_exit::ShardExit;
pub use shard_options::ShardOptions;
pub use shard_outcome::ShardOutcome;
pub use shard_signals::ShardSignals;
pub use shard_turbo_run::ShardTurboRun;

#[cfg(test)]
mod tests;

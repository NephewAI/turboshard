//! The shard scheduler: orders ready tasks, gates them on setups, adds env.

mod derivation;
mod exports;
mod hooks;
mod needs;
mod readiness;
mod shard;

pub(crate) use derivation::NeedDerivation;
pub use needs::TaskNeeds;
pub use readiness::{
    CapabilityReadiness, CapabilitySetupError, ExportsFuture, SetupExports,
};
pub use shard::ShardScheduler;

#[cfg(test)]
mod tests;

//! The scheduler that a shard's turbo run uses: it orders ready tasks, holds
//! them until their setups finish, and adds environment variables.

mod batch_hooks;
mod derivation;
mod exports;
mod gating;
mod hooks;
mod needs;
mod ram_gate;
mod readiness;
mod run_environment;
mod shard;
mod trace_hooks;

pub(crate) use derivation::NeedDerivation;
pub use needs::TaskNeeds;
pub use readiness::{
    CapabilityReadiness, CapabilitySetupError, ExportsFuture, FailureFuture,
    SetupExports, TaskFailureListener,
};
pub use shard::ShardScheduler;

#[cfg(test)]
mod scheduler_tests;

//! The gate: the run's verdict from every job's result, as pure rules.

mod error;
mod inputs;
mod io;
mod results;
mod verdict;

pub use self::error::GateError;
pub use self::inputs::GateInputs;
pub use self::io::{GateIo, PlannedShard, StoredPlan, TaskFailure, WhyFailed};
pub use self::results::{JobCount, JobResult, JobResults};
pub use self::verdict::{GateVerdict, NewerRun, VerdictOutcome};

#[cfg(test)]
mod tests;

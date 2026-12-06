//! The gate: the run's verdict from every job's result, as pure rules.

mod gate_error;
mod gate_inputs;
mod gate_io;
mod job_results;
mod gate_verdict;

pub use self::gate_error::GateError;
pub use self::gate_inputs::GateInputs;
pub use self::gate_io::{GateIo, PlannedShard, StoredPlan, TaskFailure, WhyFailed};
pub use self::job_results::{JobCount, JobResult, JobResults};
pub use self::gate_verdict::{GateVerdict, NewerRun, VerdictOutcome};

#[cfg(test)]
mod tests;

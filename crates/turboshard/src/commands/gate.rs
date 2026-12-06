//! The gate: the run's verdict from every job's result, as pure rules.

mod gate_error;
mod gate_inputs;
mod gate_io;
mod gate_verdict;
mod job_results;

pub use self::gate_error::GateError;
pub use self::gate_inputs::GateInputs;
pub use self::gate_io::{PlannedShard, StoredPlan, TaskFailure, WhyFailed};
pub use self::gate_verdict::{GateVerdict, NewerRun, VerdictOutcome};
pub use self::job_results::{JobCount, JobResult, JobResults};

#[cfg(test)]
mod tests;

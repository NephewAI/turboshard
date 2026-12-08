//! The `gate` command, which turns the results of every job into one verdict
//! for the run.

pub(crate) mod error;
mod inputs;
mod io;
mod job_results;
mod verdict;

pub use self::inputs::GateInputs;
pub use self::job_results::JobCount;
pub use self::verdict::NewerRun;

#[cfg(test)]
mod gate_tests;

//! The gate: the run's verdict from every job's result, as pure rules.

pub(crate) mod error;
mod inputs;
mod io;
mod job_results;
mod verdict;

pub use self::inputs::GateInputs;
pub use self::job_results::JobCount;
pub use self::verdict::NewerRun;

#[cfg(test)]
mod tests;

//! A fixed fleet to probe before planning.

use turboshard_plan::PoolName;

use crate::runner_capacity::RunnerCapacity;

/// A fixed fleet to probe before planning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FleetProbe<'a> {
    /// The pool.
    pub pool: &'a PoolName,
    /// How it is counted.
    pub capacity: &'a RunnerCapacity,
}

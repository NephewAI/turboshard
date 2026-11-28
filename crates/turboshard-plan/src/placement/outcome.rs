//! What a placement wanted and warned about.

use std::collections::BTreeMap;

use super::PlacedRunners;
use crate::names::{JobGroup, PoolName};
use crate::note::PlanNote;
use crate::runner_count::RunnerCount;

impl PlacedRunners {
    /// What each job group's formula wanted, within its cap.
    #[must_use]
    pub fn wanted_runners(&self) -> &BTreeMap<JobGroup, RunnerCount> {
        &self.wanted
    }

    /// Whether a full fixed fleet was queued on.
    #[must_use]
    pub fn queues_on(&self, pool: &PoolName) -> bool {
        self.queued
            .iter()
            .any(|at| self.names.get(at.0) == Some(pool))
    }

    /// Whether the formula wanted more runners than the matrix holds.
    #[must_use]
    pub fn warns_that_the_matrix_is_full(&self) -> bool {
        self.notes
            .iter()
            .any(|note| matches!(note, PlanNote::MatrixFull { .. }))
    }

    /// The warnings.
    #[must_use]
    pub fn placement_notes(&self) -> &[PlanNote] {
        &self.notes
    }
}

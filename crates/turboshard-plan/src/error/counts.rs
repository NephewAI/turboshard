//! The unserved-task record that a [`PlanError`](crate::PlanError) reports.

use std::fmt;

use bolero_generator::{TypeGenerator, produce};
use itertools::Itertools;
use serde::Serialize;

use crate::names::CapName;
use crate::tasks::input::TaskKey;

/// # Unserved Task
///
/// A task that no pool can run, together with the capabilities it needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TypeGenerator)]
pub struct UnservedTask {
    /// The task that no pool can take.
    pub task: TaskKey,
    /// The capabilities the task needs, from its `needs:` tags. Empty means it
    /// needs none.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub needs: Vec<CapName>,
}

impl fmt::Display for UnservedTask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} needs {}", self.task, self.needs.iter().join(", "))
    }
}

#[cfg(test)]
mod counts_tests;

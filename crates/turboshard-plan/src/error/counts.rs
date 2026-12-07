//! The unserved task an error reports.

use std::fmt;

use bolero_generator::{TypeGenerator, produce};
use itertools::Itertools;
use serde::Serialize;

use crate::names::CapName;
use crate::tasks::input::TaskKey;

/// A task no pool can take, and what it needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TypeGenerator)]
pub struct UnservedTask {
    /// The task.
    pub task: TaskKey,
    /// The capabilities it needs.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub needs: Vec<CapName>,
}

impl fmt::Display for UnservedTask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} needs {}", self.task, self.needs.iter().join(", "))
    }
}

#[cfg(test)]
mod tests;

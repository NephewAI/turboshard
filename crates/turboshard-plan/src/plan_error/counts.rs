//! The unserved task an error reports.

use std::fmt;

use bolero_generator::TypeGenerator;
use serde::Serialize;

use super::comma_list::CommaList;
use crate::names::CapName;
use crate::task::TaskKey;

/// A task no pool can take, and what it needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TypeGenerator)]
pub struct UnservedTask {
    /// The task.
    pub task: TaskKey,
    /// The capabilities it needs.
    pub needs: CommaList<CapName>,
}

impl fmt::Display for UnservedTask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} needs {}", self.task, self.needs)
    }
}

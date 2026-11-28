//! One failed task.

use turboshard_plan::{TaskHash, TaskKey};

use crate::turbo::cache::{ErrorLine, ExitStatus};

/// One failed task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailedTask {
    /// The task.
    pub task: TaskKey,
    /// Turbo's hash for it.
    pub hash: Option<TaskHash>,
    /// Its exit code, when it ran to one.
    pub exit: Option<ExitStatus>,
    /// The first error line of its log, else why it never ran.
    pub error: ErrorLine,
}

//! How a task ran.

use serde::Deserialize;

use crate::turbo::cache::{Cause, ExitStatus};

/// How a task ran.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Execution {
    /// Its exit code, when it ran to one.
    pub exit_code: Option<ExitStatus>,
    /// Why it never ran, or was killed.
    pub error: Option<Cause>,
}

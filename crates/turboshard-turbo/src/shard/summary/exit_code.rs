//! The exit code of a task as the run summary records it.

use bolero_generator::TypeGenerator;
use serde::Serialize;

/// # Task Exit Code
///
/// A task's process exit code as turbo reports it in the run summary; zero
/// means success.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    serde::Deserialize,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct TaskExitCode(pub i32);

//! A task's exit code as turbo reports it.

use bolero_generator::TypeGenerator;
use serde::Serialize;

/// A task's exit code as turbo reports it.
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

//! A task's exit code.

use bolero_generator::TypeGenerator;
use serde::Serialize;

/// A task's exit code.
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
pub struct ExitStatus(pub i32);

//! The small values a failed record holds.

use bolero_generator::TypeGenerator;
use serde::Serialize;

/// The format version of a failed record.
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
pub struct RecordVersion(pub u8);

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

text_type!(
    /// The first line of a failed task's log that looks like an error.
    ErrorLine
);

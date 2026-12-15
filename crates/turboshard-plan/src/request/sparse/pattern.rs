//! The [`SparsePattern`] type: one line of a sparse-checkout file.

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// # Sparse Checkout Pattern
///
/// One line of a sparse-checkout file in non-cone mode, as `.gitignore` writes
/// it, such as `/migrations/` or `/**/package.json`. It is never empty and
/// never spans lines, so a set joins into one pattern per line.
///
/// # Examples
///
/// ```
/// use turboshard_plan::SparsePattern;
///
/// assert!(SparsePattern::try_from("/migrations/".to_owned()).is_ok());
/// assert!(SparsePattern::try_from("a\nb".to_owned()).is_err());
/// ```
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String")]
pub struct SparsePattern(
    #[generator(produce::<String>().with().chars('/'..='c').len(1usize..=3))]
    String,
);

/// # Invalid Sparse Pattern Error
///
/// The error for a sparse-checkout pattern that is empty or has a line break.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SparsePatternError {
    /// The pattern has no characters.
    #[error("a sparse-checkout pattern cannot be empty")]
    Empty,
    /// The pattern holds a line break, so it would be several patterns.
    #[error("a sparse-checkout pattern cannot span lines: `{0}`")]
    SpansLines(String),
}

impl TryFrom<String> for SparsePattern {
    type Error = SparsePatternError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        match (raw.is_empty(), raw.contains(['\n', '\r'])) {
            (true, _) => Err(SparsePatternError::Empty),
            (_, true) => Err(SparsePatternError::SpansLines(raw)),
            _ => Ok(Self(raw)),
        }
    }
}

impl From<SparsePattern> for String {
    fn from(pattern: SparsePattern) -> Self {
        pattern.0
    }
}

impl SparsePattern {
    /// # Pattern Text
    ///
    /// Returns the pattern as one line of text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

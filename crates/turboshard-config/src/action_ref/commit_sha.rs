//! A full commit SHA.

use std::str::FromStr;

use bolero_generator::{TypeGenerator, produce};

/// A full commit SHA, 40 hex digits.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub struct CommitSha(
    #[generator(
        produce::<String>().with().chars('a'..='f').len(40usize..=40)
    )]
    pub String,
);

/// Text that isn't 40 hex digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a full commit SHA of 40 hex digits")]
pub struct CommitShaError;

impl FromStr for CommitSha {
    type Err = CommitShaError;

    fn from_str(text: &str) -> Result<Self, CommitShaError> {
        let hex = text.chars().all(|digit| digit.is_ascii_hexdigit());
        (text.len() == 40 && hex)
            .then(|| Self(text.to_ascii_lowercase()))
            .ok_or(CommitShaError)
    }
}

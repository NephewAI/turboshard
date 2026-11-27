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

impl FromStr for CommitSha {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        let hex = text.chars().all(|digit| digit.is_ascii_hexdigit());
        (text.len() == 40 && hex)
            .then(|| Self(text.to_ascii_lowercase()))
            .ok_or(())
    }
}

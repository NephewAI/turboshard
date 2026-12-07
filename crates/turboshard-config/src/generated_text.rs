//! Generators for the short text and commit SHAs that generated configs and
//! their tests use.

use bolero_generator::{ValueGenerator, produce};
use gix_hash::ObjectId;

/// Generates a string of one to three characters, each from `a` to `c`.
pub(crate) fn generate_text() -> impl ValueGenerator<Output = String> {
    produce::<String>().with().chars('a'..='c').len(1usize..=3)
}

/// Generates either `None` or a string from `generate_text`.
pub(crate) fn generate_optional_text()
-> impl ValueGenerator<Output = Option<String>> {
    produce::<Option<String>>().with().value(generate_text())
}

/// Generates a commit SHA from twenty random bytes.
pub(crate) fn generate_commit_sha() -> impl ValueGenerator<Output = ObjectId> {
    produce::<[u8; 20]>().map_gen(ObjectId::from)
}

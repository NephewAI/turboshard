//! Short text that generated configs and their tests are built from.

use bolero_generator::{ValueGenerator, produce};
use gix_hash::ObjectId;

/// Short text for generated configs: one to three of `a`..`c`.
pub(crate) fn generate_text() -> impl ValueGenerator<Output = String> {
    produce::<String>().with().chars('a'..='c').len(1usize..=3)
}

/// Optional short text, as `generate_text` makes it.
pub(crate) fn generate_optional_text()
-> impl ValueGenerator<Output = Option<String>> {
    produce::<Option<String>>().with().value(generate_text())
}

/// Any commit SHA, from twenty random bytes.
pub(crate) fn generate_commit_sha() -> impl ValueGenerator<Output = ObjectId> {
    produce::<[u8; 20]>().map_gen(ObjectId::from)
}

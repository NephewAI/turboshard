//! Short text that generated configs and their tests are built from.

use bolero_generator::{ValueGenerator, produce};

/// Short text for generated configs: one to three of `a`..`c`.
pub(crate) fn generate_text() -> impl ValueGenerator<Output = String> {
    produce::<String>().with().chars('a'..='c').len(1usize..=3)
}

/// Optional short text, as `generate_text` makes it.
pub(crate) fn generate_optional_text()
-> impl ValueGenerator<Output = Option<String>> {
    produce::<Option<String>>().with().value(generate_text())
}

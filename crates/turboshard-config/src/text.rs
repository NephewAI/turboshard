//! Setup ids and input names, kept as types for the id field and the map key.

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

/// A step's id, which later steps read outputs by.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    bolero_generator::TypeGenerator,
)]
#[serde(transparent)]
pub struct StepId(#[generator(generate_text())] pub String);

/// The name of one of an action's inputs, which keys a map.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    bolero_generator::TypeGenerator,
)]
#[serde(transparent)]
pub struct StepInput(#[generator(generate_text())] pub String);

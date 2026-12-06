//! The ids and input names a step is keyed by.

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
pub struct StepId(#[generator(crate::generate_text())] pub String);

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
pub struct StepInput(#[generator(crate::generate_text())] pub String);

impl From<&str> for StepId {
    fn from(text: &str) -> Self {
        Self(text.to_owned())
    }
}

impl From<String> for StepId {
    fn from(text: String) -> Self {
        Self(text)
    }
}

impl std::fmt::Display for StepId {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(&self.0)
    }
}

impl From<&str> for StepInput {
    fn from(text: &str) -> Self {
        Self(text.to_owned())
    }
}

impl From<String> for StepInput {
    fn from(text: String) -> Self {
        Self(text)
    }
}

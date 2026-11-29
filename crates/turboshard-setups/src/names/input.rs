//! The name of an action input, kept as a type for the maps it keys.

/// An input's name, lower-case with its hyphens, as in `defer-to`.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
    ::bolero_generator::TypeGenerator,
)]
#[serde(transparent)]
pub struct InputName(pub String);

impl From<&str> for InputName {
    fn from(text: &str) -> Self {
        Self(text.to_owned())
    }
}

impl From<String> for InputName {
    fn from(text: String) -> Self {
        Self(text)
    }
}

impl std::borrow::Borrow<str> for InputName {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for InputName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

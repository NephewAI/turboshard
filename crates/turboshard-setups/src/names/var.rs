//! The name of an environment variable, kept as a type for the maps it keys.

/// The name of an environment variable.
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
pub struct VarName(pub String);

impl From<&str> for VarName {
    fn from(text: &str) -> Self {
        Self(text.to_owned())
    }
}

impl From<String> for VarName {
    fn from(text: String) -> Self {
        Self(text)
    }
}

impl std::borrow::Borrow<str> for VarName {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for VarName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

//! A path from the file's root to a key.

use std::fmt;

/// A path from the file's root to a key, like `pools.trx.has.1`.
///
/// # Examples
///
/// ```
/// use turboshard_config::KeyPath;
///
/// let path = KeyPath::from_root().with_key("pools").with_key("trx");
/// assert_eq!(path.to_string(), "pools.trx");
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyPath(pub(super) Vec<String>);

impl KeyPath {
    /// The file's root.
    #[must_use]
    pub fn from_root() -> Self {
        Self::default()
    }

    /// This path and one more key; a list item is its index.
    #[must_use]
    pub fn with_key(&self, key: impl Into<String>) -> Self {
        Self(self.0.iter().cloned().chain([key.into()]).collect())
    }
}

impl fmt::Display for KeyPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.join("."))
    }
}

impl From<&serde_path_to_error::Path> for KeyPath {
    fn from(path: &serde_path_to_error::Path) -> Self {
        use serde_path_to_error::Segment;
        Self(
            path.iter()
                .filter(|step| !matches!(step, Segment::Unknown))
                .map(|step| match step {
                    Segment::Seq { index } => index.to_string(),
                    other => other.to_string(),
                })
                .collect(),
        )
    }
}

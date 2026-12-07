//! The `KeyPath` type, which addresses a key in the config file.

use std::fmt;

/// # Config Key Path
///
/// The path from the file's root to a key, such as `pools.trx.has.1`. A list
/// item appears as its index.
///
/// # Examples
///
/// ```
/// use turboshard_config::KeyPath;
///
/// let path = KeyPath::default().with_key("pools").with_key("trx");
/// assert_eq!(path.to_string(), "pools.trx");
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyPath(pub(super) Vec<String>);

impl KeyPath {
    /// # Extend Key Path
    ///
    /// Returns this path with one more key appended; a list item is written as
    /// its index.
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

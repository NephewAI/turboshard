//! A path from the file's root to a key.

use std::fmt;

/// An item's position in a list, from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemIndex(pub usize);

/// A path from the file's root to a key, like `pools.trx.capacity.group`.
///
/// # Examples
///
/// ```
/// use turboshard_config::{ItemIndex, KeyPath};
///
/// let pools = KeyPath::from_root().with_key("pools");
/// let path = pools.with_key("trx").with_key("has").with_item(ItemIndex(1));
/// assert_eq!(path.to_string(), "pools.trx.has.1");
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyPath(Vec<String>);

impl KeyPath {
    /// The file's root.
    #[must_use]
    pub fn from_root() -> Self {
        Self::default()
    }

    /// This path and one more key.
    #[must_use]
    pub fn with_key(&self, key: impl Into<String>) -> Self {
        let mut segments = self.0.clone();
        segments.push(key.into());
        Self(segments)
    }

    /// This path and one list item.
    #[must_use]
    pub fn with_item(&self, index: ItemIndex) -> Self {
        self.with_key(index.0.to_string())
    }

    /// This path, then each path above it, down to the root.
    pub fn walk_up(&self) -> impl Iterator<Item = Self> + '_ {
        (0..=self.0.len())
            .rev()
            .map(|len| Self(self.0.iter().take(len).cloned().collect()))
    }

    /// The last key, or none at the root.
    #[must_use]
    pub fn last_key(&self) -> Option<&String> {
        self.0.last()
    }
}

impl fmt::Display for KeyPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut segments = self.0.iter();
        if let Some(first) = segments.next() {
            write!(f, "{first}")?;
        }
        segments.try_for_each(|segment| write!(f, ".{segment}"))
    }
}

impl From<&serde_path_to_error::Path> for KeyPath {
    fn from(path: &serde_path_to_error::Path) -> Self {
        use serde_path_to_error::Segment as PathSegment;
        path.iter()
            .filter(|step| !matches!(step, PathSegment::Unknown))
            .fold(Self::from_root(), |built, step| match step {
                PathSegment::Seq { index } => {
                    built.with_item(ItemIndex(*index))
                }
                other => built.with_key(other.to_string()),
            })
    }
}

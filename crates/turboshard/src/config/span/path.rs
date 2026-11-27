//! A path from the file's root to a key.

use std::fmt;

use crate::config::text::config_text;

config_text!(
    /// One step of a key path: a key, or an item's index.
    Segment
);

/// An item's position in a list, from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemIndex(pub usize);

/// A path from the file's root to a key, like `pools.trx.capacity.group`.
///
/// # Examples
///
/// ```
/// use turboshard::config::{ItemIndex, KeyPath};
///
/// let pools = KeyPath::root().key("pools");
/// let path = pools.key("trx").key("has").item(ItemIndex(1));
/// assert_eq!(path.to_string(), "pools.trx.has.1");
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyPath(Vec<Segment>);

impl KeyPath {
    /// The file's root.
    #[must_use]
    pub fn root() -> Self {
        Self::default()
    }

    /// This path and one more key.
    #[must_use]
    pub fn key(&self, key: impl Into<Segment>) -> Self {
        let mut segments = self.0.clone();
        segments.push(key.into());
        Self(segments)
    }

    /// This path and one list item.
    #[must_use]
    pub fn item(&self, index: ItemIndex) -> Self {
        self.key(Segment::from(index.0.to_string()))
    }

    /// The path without its last key, or none at the root.
    #[must_use]
    pub fn parent(&self) -> Option<Self> {
        let mut segments = self.0.clone();
        segments.pop()?;
        Some(Self(segments))
    }

    /// The last key, or none at the root.
    #[must_use]
    pub fn last(&self) -> Option<&Segment> {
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
        use serde_path_to_error::Segment as Step;
        path.iter().fold(Self::root(), |built, step| match step {
            Step::Seq { index } => built.item(ItemIndex(*index)),
            Step::Map { key } => built.key(key.clone()),
            Step::Enum { variant } => built.key(variant.clone()),
            Step::Unknown => built,
        })
    }
}

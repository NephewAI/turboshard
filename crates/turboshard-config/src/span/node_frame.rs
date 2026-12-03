//! A mapping or list the builder is inside, and where its next node goes.

use super::key_path::{ItemIndex, KeyPath};
use crate::source_text::SourceOffset;

/// A mapping or list the builder is inside.
#[derive(Debug)]
pub(super) enum NodeFrame {
    /// A mapping; `key` is the key read and not yet given its value.
    Mapping {
        /// The mapping's path.
        path: KeyPath,
        /// The key waiting for a value.
        key: Option<(String, SourceOffset)>,
    },
    /// A list; `next` is the next item's index.
    Sequence {
        /// The list's path.
        path: KeyPath,
        /// The next item.
        next: ItemIndex,
    },
}

/// Where a node goes in its parent, and where its key starts.
pub(super) struct NodeSlot {
    /// The node's path.
    pub(super) path: KeyPath,
    /// Where its key starts; a list item has none.
    pub(super) key: Option<SourceOffset>,
}

impl NodeFrame {
    /// A mapping at this path.
    pub(super) fn open_mapping(path: KeyPath) -> Self {
        Self::Mapping { path, key: None }
    }

    /// A list at this path.
    pub(super) fn open_sequence(path: KeyPath) -> Self {
        Self::Sequence {
            path,
            next: ItemIndex(0),
        }
    }

    /// Where the next node goes; a key is held back until its value.
    pub(super) fn place_node(
        &mut self,
        node: SourceOffset,
        scalar: Option<&str>,
    ) -> Option<NodeSlot> {
        match self {
            Self::Sequence { path, next } => {
                let at = path.with_item(*next);
                *next = ItemIndex(next.0.saturating_add(1));
                Some(NodeSlot {
                    path: at,
                    key: None,
                })
            }
            Self::Mapping { path, key } => {
                let Some((name, start)) = key.take() else {
                    *key = Some((scalar.unwrap_or("").to_owned(), node));
                    return None;
                };
                Some(NodeSlot {
                    path: path.with_key(name),
                    key: Some(start),
                })
            }
        }
    }
}

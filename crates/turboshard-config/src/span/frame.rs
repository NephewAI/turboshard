//! A mapping or list the builder is inside, and where its next node goes.

use super::path::{ItemIndex, KeyPath};
use crate::source::SourceOffset;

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

/// What a node is in its parent: where it goes and what its key is.
pub(super) struct NodePlace {
    /// The node's path.
    pub(super) path: KeyPath,
    /// Where its key starts; a list item has none.
    pub(super) key: Option<SourceOffset>,
}

impl NodeFrame {
    /// A mapping or list at this path.
    pub(super) fn open_frame(path: KeyPath, mapping: bool) -> Self {
        if mapping {
            Self::Mapping { path, key: None }
        } else {
            Self::Sequence {
                path,
                next: ItemIndex(0),
            }
        }
    }

    /// Where the next node goes; a key is held back until its value.
    pub(super) fn place_node(
        &mut self,
        node: SourceOffset,
        scalar: Option<&str>,
    ) -> Option<NodePlace> {
        match self {
            Self::Sequence { path, next } => {
                let at = path.with_item(*next);
                *next = ItemIndex(next.0.saturating_add(1));
                Some(NodePlace {
                    path: at,
                    key: None,
                })
            }
            Self::Mapping { path, key } => {
                let Some((name, start)) = key.take() else {
                    *key = Some((scalar.unwrap_or("").to_owned(), node));
                    return None;
                };
                Some(NodePlace {
                    path: path.with_key(name),
                    key: Some(start),
                })
            }
        }
    }
}

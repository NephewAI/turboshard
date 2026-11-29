//! A mapping or list the builder is inside, and where its next node goes.

use super::path::{ItemIndex, KeyPath, Segment};
use crate::config::source::Offset;

/// A mapping or list the builder is inside.
#[derive(Debug)]
pub(super) enum Frame {
    /// A mapping; `key` is the key read and not yet given its value.
    Mapping {
        /// The mapping's path.
        path: KeyPath,
        /// The key waiting for a value.
        key: Option<(Segment, Offset)>,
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
pub(super) struct Place {
    /// The node's path.
    pub(super) path: KeyPath,
    /// Where its key starts; a list item has none.
    pub(super) key: Option<Offset>,
}

impl Frame {
    /// A mapping or list at this path.
    pub(super) fn open(path: KeyPath, mapping: bool) -> Self {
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
    pub(super) fn place(
        &mut self,
        node: Offset,
        scalar: Option<&str>,
    ) -> Option<Place> {
        match self {
            Self::Sequence { path, next } => {
                let at = path.item(*next);
                *next = ItemIndex(next.0.saturating_add(1));
                Some(Place {
                    path: at,
                    key: None,
                })
            }
            Self::Mapping { path, key } => {
                let Some((name, start)) = key.take() else {
                    *key = Some((Segment::from(scalar.unwrap_or("")), node));
                    return None;
                };
                Some(Place {
                    path: path.key(name),
                    key: Some(start),
                })
            }
        }
    }
}

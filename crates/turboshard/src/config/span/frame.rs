//! A mapping or list the builder is inside, and where its next node goes.

use super::path::{ItemIndex, KeyPath, Segment};
use crate::config::source::ByteSpan;

/// A mapping or list the builder is inside.
#[derive(Debug)]
pub(super) enum Frame {
    /// A mapping; `key` is the key read and not yet given its value.
    Mapping {
        /// The mapping's path.
        path: KeyPath,
        /// The key waiting for a value.
        key: Option<(Segment, ByteSpan)>,
        /// Where the mapping started.
        start: ByteSpan,
        /// Where its last value ended.
        end: ByteSpan,
    },
    /// A list; `next` is the next item's index.
    Sequence {
        /// The list's path.
        path: KeyPath,
        /// The next item.
        next: ItemIndex,
        /// Where the list started.
        start: ByteSpan,
        /// Where its last item ended.
        end: ByteSpan,
    },
}

/// What a node is in its parent: where it goes and what its key is.
pub(super) struct Place {
    /// The node's path.
    pub(super) path: KeyPath,
    /// Its key's text; a list item's own text when none.
    pub(super) key: Option<ByteSpan>,
}

impl Frame {
    /// A mapping that starts here.
    pub(super) fn mapping(path: KeyPath, start: ByteSpan) -> Self {
        Self::Mapping {
            path,
            key: None,
            start,
            end: start,
        }
    }

    /// A list that starts here.
    pub(super) fn sequence(path: KeyPath, start: ByteSpan) -> Self {
        Self::Sequence {
            path,
            next: ItemIndex(0),
            start,
            end: start,
        }
    }

    /// Where the next node goes; a key is held back until its value.
    pub(super) fn place(
        &mut self,
        node: ByteSpan,
        scalar: Option<&str>,
    ) -> Option<Place> {
        match self {
            Self::Sequence {
                path, next, end, ..
            } => {
                let at = path.item(*next);
                *next = ItemIndex(next.0.saturating_add(1));
                *end = node;
                Some(Place {
                    path: at,
                    key: None,
                })
            }
            Self::Mapping { path, key, end, .. } => {
                let Some((name, key_span)) = key.take() else {
                    *key = Some((Segment::from(scalar.unwrap_or("")), node));
                    return None;
                };
                *end = node;
                Some(Place {
                    path: path.key(name),
                    key: Some(key_span),
                })
            }
        }
    }

    /// Stretches where its last node ended.
    pub(super) fn stretch(&mut self, whole: ByteSpan) {
        let (Self::Mapping { end, .. } | Self::Sequence { end, .. }) = self;
        *end = whole;
    }

    /// The path, and the span from its start to its last node's end.
    pub(super) fn finished(self) -> (KeyPath, ByteSpan) {
        let (Self::Mapping {
            path, start, end, ..
        }
        | Self::Sequence {
            path, start, end, ..
        }) = self;
        let whole = ByteSpan {
            start: start.start,
            end: end.end.max(start.end),
        };
        (path, whole)
    }
}

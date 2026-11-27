//! Byte ranges for every key and value in the file, from one pass over its events.

use std::collections::BTreeMap;
use std::fmt;

use super::text::config_text;
use saphyr_parser::{
    Event, Parser, ScanError, Span as Scanned, SpannedEventReceiver,
};

use super::error::ConfigError;
use super::source::{ByteSpan, Offsets, SourceText};
use crate::actions::protocol::SourcePath;

config_text!(
    /// One step of a key path: a key, or an item's index.
    Segment
);

/// An item's position in a list, from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemIndex(pub usize);

/// A path from the file's root to a key, such as `pools.trx.capacity.runner-group`.
///
/// # Examples
///
/// ```
/// use turboshard::config::{ItemIndex, KeyPath};
///
/// let path = KeyPath::root().key("pools").key("trx").key("has").item(ItemIndex(1));
/// assert_eq!(path.to_string(), "pools.trx.has.1");
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyPath(Vec<Segment>);

/// Where a key and its value sit in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// The key's text; a list item has none, so this is its value.
    pub key: ByteSpan,
    /// The value's text, a whole mapping or list included.
    pub value: ByteSpan,
}

/// Every key path in the file and where it sits.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpanIndex {
    /// Spans by path; looked up, and walked in path order.
    spans: BTreeMap<KeyPath, Span>,
}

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

impl SpanIndex {
    /// Indexes the file's keys and values.
    pub fn from_yaml(
        path: &SourcePath,
        text: &SourceText,
    ) -> Result<Self, ConfigError> {
        let mut builder = Builder::new(text);
        let mut parser = Parser::new_from_str(text.as_ref());
        parser
            .load(&mut builder, false)
            .map_err(|error| ConfigError::scan(path, &error))?;
        Ok(Self {
            spans: builder.spans,
        })
    }

    /// Where a path sits, if the file has it.
    #[must_use]
    pub fn get(&self, path: &KeyPath) -> Option<&Span> {
        self.spans.get(path)
    }

    /// Every path in the file, in order.
    pub fn paths(&self) -> impl Iterator<Item = (&KeyPath, &Span)> {
        self.spans.iter()
    }
}

/// A mapping or list the builder is inside.
#[derive(Debug)]
enum Frame {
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
struct Place {
    /// The node's path.
    path: KeyPath,
    /// Its key's text; a list item's own text when none.
    key: Option<ByteSpan>,
}

/// Collects spans from the parser's events.
struct Builder {
    /// Char positions to byte offsets.
    offsets: Offsets,
    /// The containers the parser is inside, innermost last.
    stack: Vec<Frame>,
    /// What's collected so far.
    spans: BTreeMap<KeyPath, Span>,
}

impl Builder {
    /// A builder for this file.
    fn new(text: &SourceText) -> Self {
        Self {
            offsets: Offsets::new(text),
            stack: Vec::new(),
            spans: BTreeMap::new(),
        }
    }

    /// The bytes a scanned span covers.
    fn bytes(&self, scanned: Scanned) -> ByteSpan {
        self.offsets
            .span(scanned.start.index(), scanned.end.index())
    }

    /// Where the next node goes; a key is held back until its value.
    fn place(&mut self, node: ByteSpan, scalar: Option<&str>) -> Option<Place> {
        match self.stack.last_mut() {
            None => Some(Place {
                path: KeyPath::root(),
                key: None,
            }),
            Some(Frame::Sequence {
                path, next, end, ..
            }) => {
                let at = path.item(*next);
                *next = ItemIndex(next.0.saturating_add(1));
                *end = node;
                Some(Place {
                    path: at,
                    key: None,
                })
            }
            Some(Frame::Mapping { path, key, end, .. }) => {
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

    /// Records a finished value.
    fn record(&mut self, place: Place, value: ByteSpan) {
        let key = place.key.unwrap_or(value);
        self.spans.insert(place.path, Span { key, value });
    }

    /// Starts a mapping or list.
    fn open(&mut self, start: ByteSpan, mapping: bool) {
        let place = self.place(start, None);
        let path = place.as_ref().map(|at| at.path.clone());
        if let Some(place) = place {
            self.record(place, start);
        }
        let path = path.unwrap_or_default();
        self.stack.push(if mapping {
            Frame::Mapping {
                path,
                key: None,
                start,
                end: start,
            }
        } else {
            Frame::Sequence {
                path,
                next: ItemIndex(0),
                start,
                end: start,
            }
        });
    }

    /// Ends the innermost container, stretching its span over its contents.
    fn close(&mut self) {
        let Some(frame) = self.stack.pop() else {
            return;
        };
        let (path, start, end) = match frame {
            Frame::Mapping {
                path, start, end, ..
            }
            | Frame::Sequence {
                path, start, end, ..
            } => (path, start, end),
        };
        let whole = ByteSpan {
            start: start.start,
            end: end.end.max(start.end),
        };
        if let Some(span) = self.spans.get_mut(&path) {
            let item = span.key == span.value;
            span.value = whole;
            if item {
                span.key = whole;
            }
        }
        if let Some(Frame::Mapping { end, .. } | Frame::Sequence { end, .. }) =
            self.stack.last_mut()
        {
            *end = whole;
        }
    }
}

impl SpannedEventReceiver<'_> for Builder {
    fn on_event(&mut self, event: Event<'_>, scanned: Scanned) {
        let node = self.bytes(scanned);
        match event {
            Event::Scalar(text, ..) => {
                if let Some(place) = self.place(node, Some(text.as_ref())) {
                    self.record(place, node);
                }
            }
            Event::Alias(_) => {
                if let Some(place) = self.place(node, None) {
                    self.record(place, node);
                }
            }
            Event::MappingStart(..) => self.open(node, true),
            Event::SequenceStart(..) => self.open(node, false),
            Event::MappingEnd | Event::SequenceEnd => self.close(),
            _ => {}
        }
    }
}

impl ConfigError {
    /// A YAML scan error, as the file's error.
    pub(super) fn scan(path: &SourcePath, error: &ScanError) -> Self {
        Self::at_marker(
            path,
            error.marker().line(),
            error.marker().col(),
            error.info(),
        )
    }
}

#[cfg(test)]
mod tests;

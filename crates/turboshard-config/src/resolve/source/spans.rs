//! The YAML event receiver that records the character span of every key and
//! value.

use std::collections::BTreeMap;
use std::ops::Range;

use miette::SourceSpan;
use saphyr_parser::{Event, Span as Scanned, SpannedEventReceiver};

use super::key::KeyPath;

/// A range of characters in the file, counted from the start of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CharSpan(pub(super) Range<usize>);

impl CharSpan {
    /// Converts the character span into the byte span of the text that miette
    /// points at.
    pub(super) fn to_byte_span(&self, text: &str) -> SourceSpan {
        let byte = |index: usize| {
            text.char_indices()
                .nth(index)
                .map_or(text.len(), |(offset, _)| offset)
        };
        let start = byte(self.0.start);
        SourceSpan::new(start.into(), byte(self.0.end).saturating_sub(start))
    }
}

/// The places where a key and its value are written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct KeySpan {
    /// The span of the key; a list item has no key, so this is its value.
    pub(super) key: CharSpan,
    /// The span of the value; a mapping or list starts where it opens.
    pub(super) value: CharSpan,
}

/// A mapping key that the parser has read while it waits for the key's value.
struct WaitingKey {
    /// The text of the key.
    name: String,
    /// The span where the key is written.
    at: CharSpan,
}

/// A mapping or list that the parser is currently inside.
enum Frame {
    /// A mapping with its path and the key that waits for its value.
    Mapping(KeyPath, Option<WaitingKey>),
    /// A list with its path and the index of its next item.
    Sequence(KeyPath, usize),
}

/// Collects the spans of keys and values from the parser's events.
#[derive(Default)]
pub(super) struct SpanBuilder {
    /// The containers that the parser is inside, with the innermost last.
    stack: Vec<Frame>,
    /// The spans collected so far, by key path.
    pub(super) spans: BTreeMap<KeyPath, KeySpan>,
}

impl SpanBuilder {
    /// Records a node. A mapping key waits for its value, while any other node
    /// is placed at once.
    fn place_node(&mut self, at: CharSpan, scalar: Option<&str>) -> KeyPath {
        let placed = match self.stack.last_mut() {
            None => Some((KeyPath::default(), at.clone())),
            Some(Frame::Sequence(path, next)) => {
                let item = path.with_key(next.to_string());
                *next = next.saturating_add(1);
                Some((item, at.clone()))
            }
            Some(Frame::Mapping(path, waiting)) => match waiting.take() {
                None => {
                    *waiting = Some(WaitingKey {
                        name: scalar.unwrap_or_default().to_owned(),
                        at: at.clone(),
                    });
                    None
                }
                Some(WaitingKey { name, at: key }) => {
                    Some((path.with_key(name), key))
                }
            },
        };
        placed.map_or_else(KeyPath::default, |(path, key)| {
            self.spans.insert(path.clone(), KeySpan { key, value: at });
            path
        })
    }
}

impl SpannedEventReceiver<'_> for SpanBuilder {
    fn on_event(&mut self, event: Event<'_>, scanned: Scanned) {
        let start = scanned.start.index();
        let whole = CharSpan(start..scanned.end.index());
        match event {
            Event::Scalar(text, ..) => {
                self.place_node(whole, Some(text.as_ref()));
            }
            Event::Alias(_) => {
                self.place_node(whole, None);
            }
            Event::MappingStart(..) => {
                let path = self.place_node(CharSpan(start..start), None);
                self.stack.push(Frame::Mapping(path, None));
            }
            Event::SequenceStart(..) => {
                let path = self.place_node(CharSpan(start..start), None);
                self.stack.push(Frame::Sequence(path, 0));
            }
            Event::MappingEnd | Event::SequenceEnd => {
                self.stack.pop();
            }
            _ => {}
        }
    }
}

//! The YAML event receiver that records the byte span of every key and value.

use std::collections::BTreeMap;

use miette::SourceSpan;
use serde_saphyr::granit_parser::{
    Event, Span as Scanned, SpannedEventReceiver,
};

use super::key::KeyPath;

/// The places where a key and its value are written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct KeySpan {
    /// The span of the key; a list item has no key, so this is its value.
    pub(super) key: SourceSpan,
    /// The span of the value; a mapping or list starts where it opens.
    pub(super) value: SourceSpan,
}

/// A mapping key that the parser has read while it waits for the key's value.
struct WaitingKey {
    /// The text of the key.
    name: String,
    /// The span where the key is written.
    at: SourceSpan,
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
    fn place_node(&mut self, at: SourceSpan, scalar: Option<&str>) -> KeyPath {
        let placed = match self.stack.last_mut() {
            None => Some((KeyPath::default(), at)),
            Some(Frame::Sequence(path, next)) => {
                let item = path.with_key(next.to_string());
                *next = next.saturating_add(1);
                Some((item, at))
            }
            Some(Frame::Mapping(path, waiting)) => match waiting.take() {
                None => {
                    *waiting = Some(WaitingKey {
                        name: scalar.unwrap_or_default().to_owned(),
                        at,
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

    /// Records one event whose node starts at `start` and covers `whole`.
    fn record_event(&mut self, event: Event<'_>, whole: SourceSpan) {
        let start = SourceSpan::new(whole.offset().into(), 0);
        match event {
            Event::Scalar { value, .. } => {
                self.place_node(whole, Some(value.as_ref()));
            }
            Event::Alias { .. } => {
                self.place_node(whole, None);
            }
            Event::MappingStart { .. } => {
                let path = self.place_node(start, None);
                self.stack.push(Frame::Mapping(path, None));
            }
            Event::SequenceStart { .. } => {
                let path = self.place_node(start, None);
                self.stack.push(Frame::Sequence(path, 0));
            }
            Event::MappingEnd { .. } | Event::SequenceEnd { .. } => {
                self.stack.pop();
            }
            _ => {}
        }
    }
}

impl SpannedEventReceiver<'_> for SpanBuilder {
    fn on_event(&mut self, event: Event<'_>, scanned: Scanned) {
        if let Some(range) = scanned.byte_range() {
            self.record_event(event, range.into());
        }
    }
}

//! Collects spans from the parser's events.

use std::collections::BTreeMap;

use saphyr_parser::{Event, Span as Scanned, SpannedEventReceiver};

use super::Span;
use super::frame::{Frame, Place};
use super::path::KeyPath;
use crate::config::source::{Offset, Offsets, SourceText};

/// Collects spans from the parser's events.
pub(super) struct Builder {
    /// Char positions to byte offsets.
    offsets: Offsets,
    /// The containers the parser is inside, innermost last.
    stack: Vec<Frame>,
    /// What's collected so far.
    pub(super) spans: BTreeMap<KeyPath, Span>,
}

impl Builder {
    /// A builder for this file.
    pub(super) fn new(text: &SourceText) -> Self {
        Self {
            offsets: Offsets::new(text),
            stack: Vec::new(),
            spans: BTreeMap::new(),
        }
    }

    /// Where the next node goes; a key is held back until its value.
    fn place(&mut self, node: Offset, scalar: Option<&str>) -> Option<Place> {
        let Some(frame) = self.stack.last_mut() else {
            return Some(Place {
                path: KeyPath::root(),
                key: None,
            });
        };
        frame.place(node, scalar)
    }

    /// Records a value that starts here.
    fn record(&mut self, place: Place, value: Offset) {
        let key = place.key.unwrap_or(value);
        self.spans.insert(place.path, Span { key, value });
    }

    /// Records a node, and gives its path.
    fn node(&mut self, start: Offset, scalar: Option<&str>) -> KeyPath {
        let place = self.place(start, scalar);
        let path = place.as_ref().map(|at| at.path.clone());
        if let Some(place) = place {
            self.record(place, start);
        }
        path.unwrap_or_default()
    }

    /// Records a mapping or list and starts reading inside it.
    fn open(&mut self, start: Offset, mapping: bool) {
        let path = self.node(start, None);
        self.stack.push(Frame::open(path, mapping));
    }
}

impl SpannedEventReceiver<'_> for Builder {
    fn on_event(&mut self, event: Event<'_>, scanned: Scanned) {
        let start = self.offsets.at(scanned.start.index());
        match event {
            Event::Scalar(text, ..) => {
                self.node(start, Some(text.as_ref()));
            }
            Event::Alias(_) => {
                self.node(start, None);
            }
            Event::MappingStart(..) => self.open(start, true),
            Event::SequenceStart(..) => self.open(start, false),
            Event::MappingEnd | Event::SequenceEnd => {
                self.stack.pop();
            }
            _ => {}
        }
    }
}

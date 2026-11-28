//! Collects spans from the parser's events.

use std::collections::BTreeMap;

use saphyr_parser::{Event, Span as Scanned, SpannedEventReceiver};

use super::Span;
use super::frame::{Frame, Place};
use super::path::KeyPath;
use crate::config::source::{ByteSpan, Offsets, SourceText};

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

    /// The bytes a scanned span covers.
    fn bytes(&self, scanned: Scanned) -> ByteSpan {
        self.offsets
            .span(scanned.start.index(), scanned.end.index())
    }

    /// Where the next node goes; a key is held back until its value.
    fn place(&mut self, node: ByteSpan, scalar: Option<&str>) -> Option<Place> {
        let Some(frame) = self.stack.last_mut() else {
            return Some(Place {
                path: KeyPath::root(),
                key: None,
            });
        };
        frame.place(node, scalar)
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
            Frame::mapping(path, start)
        } else {
            Frame::sequence(path, start)
        });
    }

    /// Ends the innermost container; a flow one's closing bracket is its end.
    fn close(&mut self, closing: ByteSpan) {
        if let Some(frame) = self.stack.last_mut()
            && closing.end > closing.start
        {
            frame.stretch(closing);
        }
        let finished = self.stack.pop().into_iter().map(Frame::finished);
        for (path, whole) in finished {
            self.spans
                .entry(path)
                .and_modify(|span| span.stretch(whole));
            for parent in self.stack.iter_mut().rev().take(1) {
                parent.stretch(whole);
            }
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
            Event::MappingEnd | Event::SequenceEnd => self.close(node),
            _ => {}
        }
    }
}

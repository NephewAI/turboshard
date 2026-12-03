//! Collects spans from the parser's events.

use std::collections::BTreeMap;

use saphyr_parser::{Event, Span as Scanned, SpannedEventReceiver};

use super::KeySpan;
use super::key_path::KeyPath;
use super::node_frame::{NodeFrame, NodeSlot};
use crate::source_text::{CharOffsets, SourceOffset, SourceText};

/// Collects spans from the parser's events.
pub(super) struct SpanBuilder {
    /// Char positions to byte offsets.
    offsets: CharOffsets,
    /// The containers the parser is inside, innermost last.
    stack: Vec<NodeFrame>,
    /// What's collected so far.
    pub(super) spans: BTreeMap<KeyPath, KeySpan>,
}

impl SpanBuilder {
    /// A builder for this file.
    pub(super) fn new(text: &SourceText) -> Self {
        Self {
            offsets: CharOffsets::from(text),
            stack: Vec::new(),
            spans: BTreeMap::new(),
        }
    }

    /// Where the next node goes; a key is held back until its value.
    fn place_node(
        &mut self,
        node: SourceOffset,
        scalar: Option<&str>,
    ) -> Option<NodeSlot> {
        let Some(frame) = self.stack.last_mut() else {
            return Some(NodeSlot {
                path: KeyPath::from_root(),
                key: None,
            });
        };
        frame.place_node(node, scalar)
    }

    /// Records a value that starts here.
    fn record_value(&mut self, slot: NodeSlot, value: SourceOffset) {
        let key = slot.key.unwrap_or(value);
        self.spans.insert(slot.path, KeySpan { key, value });
    }

    /// Records a node, and gives its path.
    fn record_node(
        &mut self,
        start: SourceOffset,
        scalar: Option<&str>,
    ) -> KeyPath {
        let slot = self.place_node(start, scalar);
        let path = slot.as_ref().map(|at| at.path.clone());
        if let Some(slot) = slot {
            self.record_value(slot, start);
        }
        path.unwrap_or_default()
    }

    /// Records a mapping or list and starts reading inside it.
    fn open_container(
        &mut self,
        start: SourceOffset,
        open_frame: fn(KeyPath) -> NodeFrame,
    ) {
        let path = self.record_node(start, None);
        self.stack.push(open_frame(path));
    }
}

impl SpannedEventReceiver<'_> for SpanBuilder {
    fn on_event(&mut self, event: Event<'_>, scanned: Scanned) {
        let start = self.offsets.find_offset(scanned.start.index());
        match event {
            Event::Scalar(text, ..) => {
                self.record_node(start, Some(text.as_ref()));
            }
            Event::Alias(_) => {
                self.record_node(start, None);
            }
            Event::MappingStart(..) => {
                self.open_container(start, NodeFrame::open_mapping);
            }
            Event::SequenceStart(..) => {
                self.open_container(start, NodeFrame::open_sequence);
            }
            Event::MappingEnd | Event::SequenceEnd => {
                self.stack.pop();
            }
            _ => {}
        }
    }
}

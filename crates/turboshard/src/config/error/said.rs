//! What serde said about a value of the wrong shape, without its position.

use crate::actions::protocol::Message;
use crate::config::nearest::{Nearest, Word};
use crate::config::span::Segment;

/// What serde said, without its position.
pub(super) struct Said {
    /// The message without its position and path.
    pub(super) message: Message,
    /// The key serde says is unknown, if it does.
    given: Option<String>,
}

/// Where serde puts the position in a message.
const POSITION: &str = " at line ";

/// How serde starts a complaint about a misspelt key or variant.
const UNKNOWN: &str = "unknown ";

impl Said {
    /// Cuts the path and position off a message.
    pub(super) fn of(text: &str) -> Self {
        let bare = text.rsplit_once(POSITION).map_or(text, |(bare, _)| bare);
        let bare = Self::unprefixed(bare);
        let given = bare
            .strip_prefix(UNKNOWN)
            .and_then(|named| named.split('`').nth(1))
            .map(str::to_owned);
        Self {
            message: Message::from(bare),
            given,
        }
    }

    /// Cuts the `path: ` that `serde_yaml_ng` puts on a message.
    fn unprefixed(text: &str) -> &str {
        match text.split_once(": ") {
            Some((head, rest)) if !head.contains([' ', '`']) => rest,
            _ => text,
        }
    }

    /// The unknown key, as a path segment.
    pub(super) fn given(&self) -> Option<Segment> {
        self.given.clone().map(Segment::from)
    }

    /// For an unknown key, did you mean the nearest of the expected ones.
    pub(super) fn suggestion(&self) -> Option<Message> {
        let text = self.message.as_ref();
        let named = text.split_once(UNKNOWN)?.1;
        let mut quoted = named.split('`').skip(1).step_by(2);
        let given = quoted.next()?;
        let near = Nearest::of(Word(given), quoted.map(Word))?;
        Some(Message::from(format!("did you mean `{}`?", near.0)))
    }
}

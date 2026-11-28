//! What serde said about a value of the wrong shape, without its position.

use crate::actions::protocol::Message;
use crate::config::nearest::{Nearest, Word};

/// A misspelt key or variant, and the ones serde expected.
struct Unknown {
    /// What was written.
    given: String,
    /// What serde listed.
    expected: Vec<String>,
}

/// What serde said, without its position.
pub(super) struct Said {
    /// The message without its position and path.
    pub(super) message: Message,
    /// The misspelling the message complains about, if it does.
    unknown: Option<Unknown>,
}

/// Where serde puts the position in a message.
const POSITION: &str = " at line ";

/// How serde starts a complaint about a misspelt key or variant.
const UNKNOWN: &str = "unknown ";

impl Said {
    /// Cuts the path and position off a message, and reads what it names.
    pub(super) fn of(text: &str) -> Self {
        let bare = text.rsplit_once(POSITION).map_or(text, |(bare, _)| bare);
        let bare = Self::unprefixed(bare);
        let unknown = bare.split_once(UNKNOWN).and_then(|(_, named)| {
            let mut quoted = named.split('`').skip(1).step_by(2);
            Some(Unknown {
                given: quoted.next()?.to_owned(),
                expected: quoted.map(str::to_owned).collect(),
            })
        });
        Self {
            message: Message::from(bare),
            unknown,
        }
    }

    /// Cuts the `path: ` that `serde_yaml_ng` puts on a message.
    fn unprefixed(text: &str) -> &str {
        match text.split_once(": ") {
            Some((head, rest)) if !head.contains([' ', '`']) => rest,
            _ => text,
        }
    }

    /// For an unknown key, did you mean the nearest of the expected ones.
    pub(super) fn suggestion(&self) -> Option<Message> {
        let Unknown { given, expected } = self.unknown.as_ref()?;
        let near = Nearest::of(Word(given), expected.iter().map(|w| Word(w)))?;
        Some(Message::from(format!("did you mean `{}`?", near.0)))
    }
}

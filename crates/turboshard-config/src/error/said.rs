//! What serde said about a value of the wrong shape, without its position.

use crate::nearest::{BorrowedName, NearestName};

/// A misspelt key or variant, and the ones serde expected.
struct UnknownSpelling {
    /// What was written.
    given: String,
    /// What serde listed.
    expected: Vec<String>,
}

/// What serde said, without its position.
pub(super) struct SerdeMessage {
    /// The message without its position and path.
    pub(super) message: String,
    /// The misspelling the message complains about, if it does.
    unknown: Option<UnknownSpelling>,
}

/// Where serde puts the position in a message.
const POSITION: &str = " at line ";

/// How serde starts a complaint about a misspelt key or variant.
const UNKNOWN: &str = "unknown ";

impl SerdeMessage {
    /// Cuts the path and position off a message, and reads what it names.
    pub(super) fn read_message(text: &str) -> Self {
        let bare = text.rsplit_once(POSITION).map_or(text, |(bare, _)| bare);
        let bare = Self::strip_path_prefix(bare);
        let unknown = bare.split_once(UNKNOWN).and_then(|(_, named)| {
            let mut quoted = named.split('`').skip(1).step_by(2);
            Some(UnknownSpelling {
                given: quoted.next()?.to_owned(),
                expected: quoted.map(str::to_owned).collect(),
            })
        });
        Self {
            message: String::from(bare),
            unknown,
        }
    }

    /// Cuts the `path: ` that `serde_yaml_ng` puts on a message.
    fn strip_path_prefix(text: &str) -> &str {
        match text.split_once(": ") {
            Some((head, rest)) if !head.contains([' ', '`']) => rest,
            _ => text,
        }
    }

    /// For an unknown key, did you mean the nearest of the expected ones.
    pub(super) fn suggestion_text(&self) -> Option<String> {
        let UnknownSpelling { given, expected } = self.unknown.as_ref()?;
        let near = NearestName::find_nearest(
            BorrowedName(given),
            expected.iter().map(|w| BorrowedName(w)),
        )?;
        Some(format!("did you mean `{}`?", near.0))
    }
}

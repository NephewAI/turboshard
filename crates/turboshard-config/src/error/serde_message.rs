//! The parsing of serde's error text into a plain message and a spelling
//! suggestion.

use crate::error::misspelt::MisspeltName;

/// A misspelt key or variant, together with the names that serde expected.
struct UnknownSpelling {
    /// The key or variant as the file wrote it.
    given: String,
    /// The names that serde listed as valid.
    expected: Vec<String>,
}

/// A serde error message with its position removed.
pub(super) struct SerdeMessage {
    /// The message text without its position and path.
    pub(super) message: String,
    /// The misspelling that the message complains about; `None` when it
    /// complains about something else.
    unknown: Option<UnknownSpelling>,
}

/// The text that serde puts before the line position in a message.
const POSITION_MARKER: &str = " at line ";

/// The plain wording for each flattened choice, replacing serde's message when
/// no key of that choice is written.
const FLATTENED_CHOICES: [(&str, &str); 2] = [
    (
        "CapacityProbe",
        "a capacity needs `runner-group: <name>` or `repo-runners: true`",
    ),
    (
        "RuleMatcher",
        "a rule needs one of `id`, `task`, `package` and `tag`",
    ),
];

/// The text that starts serde's complaint about a misspelt key or variant.
const UNKNOWN_PREFIX: &str = "unknown ";

impl From<&str> for SerdeMessage {
    /// Cuts the path and position off a message, and reads what it names.
    fn from(text: &str) -> Self {
        let bare = text
            .rsplit_once(POSITION_MARKER)
            .map_or(text, |(bare, _)| bare);
        let bare = Self::strip_path_prefix(bare);
        let bare = Self::name_flattened_choice(bare);
        let unknown = bare.split_once(UNKNOWN_PREFIX).and_then(|(_, named)| {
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
}

impl SerdeMessage {
    /// Returns the plain wording for a flattened choice that the file did not
    /// make, or the text unchanged.
    fn name_flattened_choice(text: &str) -> &str {
        text.strip_prefix("no variant of enum ")
            .and_then(|rest| rest.strip_suffix(" found in flattened data"))
            .and_then(|name| {
                FLATTENED_CHOICES.iter().find(|(known, _)| *known == name)
            })
            .map_or(text, |(_, plain)| plain)
    }

    /// Cuts the `path: ` prefix that `serde_yaml_ng` puts on a message.
    fn strip_path_prefix(text: &str) -> &str {
        match text.split_once(": ") {
            Some((head, rest)) if !head.contains([' ', '`']) => rest,
            _ => text,
        }
    }

    /// Returns a "did you mean" suggestion for an unknown key, naming the
    /// nearest expected key.
    pub(super) fn suggestion_text(&self) -> Option<String> {
        let UnknownSpelling { given, expected } = self.unknown.as_ref()?;
        let near = MisspeltName(given)
            .find_closest(expected.iter().map(String::as_str))?;
        Some(format!("did you mean `{near}`?"))
    }
}

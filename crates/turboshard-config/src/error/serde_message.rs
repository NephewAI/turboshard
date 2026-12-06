//! What serde said about a value of the wrong shape, without its position.

use crate::misspelt_name::MisspeltName;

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
const POSITION_MARKER: &str = " at line ";

/// What serde says when no key of a flattened choice is written, in plain words.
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

/// How serde starts a complaint about a misspelt key or variant.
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
    /// A flattened choice that nothing chose, said plainly.
    fn name_flattened_choice(text: &str) -> &str {
        text.strip_prefix("no variant of enum ")
            .and_then(|rest| rest.strip_suffix(" found in flattened data"))
            .and_then(|name| {
                FLATTENED_CHOICES.iter().find(|(known, _)| *known == name)
            })
            .map_or(text, |(_, plain)| plain)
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
        let near = MisspeltName(given)
            .find_closest(expected.iter().map(String::as_str))?;
        Some(format!("did you mean `{near}`?"))
    }
}

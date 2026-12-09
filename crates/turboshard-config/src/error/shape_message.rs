//! The plain message and spelling suggestion for a shape error that
//! serde-saphyr reports.

use serde_saphyr::{Error, MessageFormatter, UserMessageFormatter};

use crate::error::misspelt::MisspeltName;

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

/// A shape error's message without its position, and the "did you mean" text
/// for a misspelt key.
pub(super) struct ShapeMessage {
    /// The message text, without the position and path.
    pub(super) message: String,
    /// The nearest expected key when the error complains about a misspelt key;
    /// `None` otherwise.
    pub(super) suggestion: Option<String>,
}

impl From<&Error> for ShapeMessage {
    /// Reads the message of a serde-saphyr error, and the nearest name it
    /// expected.
    fn from(error: &Error) -> Self {
        let message = UserMessageFormatter.format_message(error);
        let suggestion = match error {
            Error::SerdeUnknownField {
                field, expected, ..
            } => MisspeltName(field)
                .find_closest(expected.iter().copied())
                .map(|near| format!("did you mean `{near}`?")),
            _ => None,
        };
        Self {
            message: Self::name_flattened_choice(&message).to_owned(),
            suggestion,
        }
    }
}

impl ShapeMessage {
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
}

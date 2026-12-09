//! This module holds the name of a file command's entry, which compares as the
//! runner's dictionaries do.

/// # File Command Entry Name
///
/// The name of a file command's entry or of an action's output. Any text is a
/// name, as the runner takes it: it may be empty and may hold `<`, a carriage
/// return or a NUL. The type keys a map and folds case the way the runner's
/// dictionary does, which a plain string key would not.
///
/// # Examples
///
/// ```
/// use turboshard_setups::protocol::EntryName;
///
/// let names = ["a<b", "\r", ""].map(EntryName::from);
/// assert_eq!(names.map(|name| name.to_string()), ["a<b", "\r", ""]);
/// ```
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    serde::Serialize,
    Ord,
    ::bolero_generator::TypeGenerator,
)]
#[serde(transparent)]
pub struct EntryName(String);

impl From<String> for EntryName {
    fn from(text: String) -> Self {
        Self(text)
    }
}

impl From<&str> for EntryName {
    fn from(text: &str) -> Self {
        Self(text.to_owned())
    }
}

impl EntryName {
    /// Returns the name upper-cased one character at a time, as the .NET
    /// ordinal comparison does.
    pub(super) fn uppercase_per_character(&self) -> Self {
        let upper = |character: char| {
            let mut upper = character.to_uppercase();
            match (upper.next(), upper.next()) {
                (Some(single), None) => single,
                _ => character,
            }
        };
        Self(self.0.chars().map(upper).collect())
    }
}

impl AsRef<str> for EntryName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::borrow::Borrow<str> for EntryName {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for EntryName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

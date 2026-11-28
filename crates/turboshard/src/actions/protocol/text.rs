//! The text newtypes of the protocols.

text_type!(
    /// Text for a person: an annotation's message, or a masked line.
    Message
);

text_type!(
    /// A short heading: an annotation's title, or a log group's name.
    Title
);

text_type!(
    /// A path as an annotation names it, relative to the workspace.
    SourcePath
);

text_type!(
    /// The value of an action output.
    OutputValue
);

text_type!(
    /// Markdown for the step summary.
    Markdown
);

/// The name of an entry in a file command's file: not empty, no `=` or NUL.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
    ::bolero_generator::TypeGenerator,
)]
#[serde(try_from = "String")]
pub struct EntryName(
    #[generator(
        <String as ::bolero_generator::TypeGeneratorWithParams>::gen_with()
            .len(1usize..=8)
            .chars(::bolero_generator::one_of((
                ::bolero_generator::one_value_of([
                    '%', ':', ',', '<', ' ', '.', '"', '\\', '/', '0', 'A',
                    'a', 'ß', 'ŉ', 'é',
                ]),
                ::bolero_generator::ValueGenerator::filter_gen(
                    ::bolero_generator::produce::<char>(),
                    |c| *c != '=' && *c != '\0',
                ),
            )))
    )]
    String,
);

/// What text failed to be an entry's name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` can't name an entry: it is empty or holds `=` or a NUL")]
pub struct EntryNameError(String);

impl TryFrom<String> for EntryName {
    type Error = EntryNameError;

    fn try_from(text: String) -> Result<Self, EntryNameError> {
        if text.is_empty() || text.contains(['=', '\0']) {
            Err(EntryNameError(text))
        } else {
            Ok(Self(text))
        }
    }
}

impl std::str::FromStr for EntryName {
    type Err = EntryNameError;

    fn from_str(text: &str) -> Result<Self, EntryNameError> {
        text.to_owned().try_into()
    }
}

impl EntryName {
    /// The name upper-cased one character for one, as .NET's ordinal compare.
    pub(super) fn upper_cased(&self) -> Self {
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

text_type!(
    /// The value of an entry in a file command's file.
    EntryValue
);

//! This module holds the name of a file command's entry, which is checked when
//! it is built.

/// # File Command Entry Name
///
/// The name of a file command's entry. It is not empty and holds no `=`, `<`,
/// NUL or line break. This is stricter than the runner, which also takes a
/// name with a lone `<` or a carriage return.
///
/// # Examples
///
/// ```
/// use turboshard_setups::protocol::EntryName;
///
/// assert!("result".parse::<EntryName>().is_ok());
/// assert!("a<b".parse::<EntryName>().is_err());
/// assert!("\r".parse::<EntryName>().is_err());
/// ```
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
                    '%', ':', ',', ' ', '.', '"', '\\', '/', '0', 'A',
                    'a', 'ß', 'ŉ', 'é',
                ]),
                ::bolero_generator::ValueGenerator::filter_gen(
                    ::bolero_generator::produce::<char>(),
                    |c| !matches!(*c, '=' | '<' | '\0' | '\n' | '\r'),
                ),
            )))
    )]
    String,
);

/// # Entry Name Error
///
/// Text that cannot be the name of an entry because it is empty or holds `=`,
/// `<`, a NUL or a line break.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{0}` can't name an entry: it is empty or holds `=`, `<`, a NUL or a \
     line break"
)]
pub struct EntryNameError(String);

impl TryFrom<String> for EntryName {
    type Error = EntryNameError;

    fn try_from(text: String) -> Result<Self, EntryNameError> {
        if text.is_empty() || text.contains(['=', '<', '\0', '\n', '\r']) {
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

//! The checked text of a batch definition: the script, the batched
//! command and the per-member tail.

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::InputText;

/// The placeholder in a batched command that stands for the members'
/// package directories.
const DIRS_PLACEHOLDER: &str = "{dirs}";

/// # Invalid Batch Text Error
///
/// The error for batch text that is empty, or a batched command that has no
/// `{dirs}` placeholder.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BatchTextError {
    /// The text had no characters.
    #[error("batch text must not be empty")]
    Empty,
    /// The batched command did not hold `{dirs}`.
    #[error("a batched command must hold {{dirs}}, got `{0}`")]
    MissingDirs(InputText),
}

/// Defines a non-empty text newtype for the batch definition.
macro_rules! batch_text {
    ($(#[$doc:meta])* $ty:ident) => {
        $(#[$doc])*
        #[derive(
            Debug,
            Clone,
            PartialEq,
            Eq,
            PartialOrd,
            Ord,
            Serialize,
            Deserialize,
            JsonSchema,
            TypeGenerator,
        )]
        #[serde(try_from = "String", into = "String")]
        #[schemars(with = "String")]
        pub struct $ty(
            #[generator(
                produce::<String>().with().chars('a'..='c').len(1usize..=3)
            )]
            String,
        );

        impl TryFrom<String> for $ty {
            type Error = BatchTextError;

            fn try_from(raw: String) -> Result<Self, Self::Error> {
                (!raw.is_empty())
                    .then_some(Self(raw))
                    .ok_or(BatchTextError::Empty)
            }
        }

        impl From<$ty> for String {
            fn from(text: $ty) -> Self {
                text.0
            }
        }

        impl AsRef<str> for $ty {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }
    };
}

batch_text!(
    /// # Batch Script
    ///
    /// The exact text of a package script that makes its task a member of
    /// a batch. It is never empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::BatchScript;
    ///
    /// let prefix = BatchScript::try_from("lint --all".to_owned()).unwrap();
    /// assert!(prefix.is_script("lint --all"));
    /// assert!(BatchScript::try_from(String::new()).is_err());
    /// ```
    BatchScript
);

batch_text!(
    /// # Batch Tail
    ///
    /// The shell command that each member still runs alone, in its package
    /// directory, after the batch found no diagnostic in it. It is never
    /// empty.
    BatchTail
);

impl BatchScript {
    /// Returns whether `script` is exactly this text.
    #[must_use]
    pub fn is_script(&self, script: &str) -> bool {
        script == self.0
    }
}

/// # Batch Command
///
/// The shell command that runs once for a whole batch, from the repository
/// root. It holds `{dirs}`, which becomes the members' package directories,
/// each in single quotes and separated by spaces.
///
/// # Examples
///
/// ```
/// use turboshard_plan::BatchCommand;
///
/// let command = BatchCommand::try_from("lint {dirs}".to_owned()).unwrap();
/// let dirs = ["libs/a".to_owned(), "libs/b".to_owned()];
/// assert_eq!(command.fill_dirs(&dirs), "lint 'libs/a' 'libs/b'");
/// assert!(BatchCommand::try_from("lint".to_owned()).is_err());
/// ```
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String")]
pub struct BatchCommand(
    #[generator(
        produce::<(String, String)>()
            .map_gen(|(head, tail)| format!("{head}{DIRS_PLACEHOLDER}{tail}"))
    )]
    String,
);

impl TryFrom<String> for BatchCommand {
    type Error = BatchTextError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        raw.contains(DIRS_PLACEHOLDER)
            .then(|| Self(raw.clone()))
            .ok_or_else(|| BatchTextError::MissingDirs(raw.into()))
    }
}

impl From<BatchCommand> for String {
    fn from(command: BatchCommand) -> Self {
        command.0
    }
}

impl BatchCommand {
    /// # Fill Batch Directories
    ///
    /// Returns the command with every `{dirs}` replaced by `dirs`, each in
    /// single quotes and separated by spaces.
    #[must_use]
    pub fn fill_dirs(&self, dirs: &[String]) -> String {
        let quoted = dirs
            .iter()
            .map(|dir| quote_word(dir))
            .collect::<Vec<_>>()
            .join(" ");
        self.0.replace(DIRS_PLACEHOLDER, &quoted)
    }
}

/// Quotes `word` for a POSIX shell as one word.
fn quote_word(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}

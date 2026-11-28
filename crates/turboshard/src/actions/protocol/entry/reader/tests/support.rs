//! A port of the runner's file-command parsing, to read the parsers against.

mod dictionary;
mod pieces;

use crate::actions::protocol::EntryFile;

pub use self::dictionary::Dictionary;
pub use self::pieces::{Ending, Piece};

/// What `EnvFileKeyValuePairs` does with a file, from `FileCommandManager.cs`.
pub struct Runner;

/// Names and values, in the order read.
pub type Entries = Vec<(String, String)>;

/// A line read from the text, and whether a line feed ended it.
struct Read {
    /// The line without its line feed.
    line: String,
    /// Whether it ended in one.
    newline: bool,
}

/// How a line starts an entry.
enum Form {
    /// `name=value`.
    Plain,
    /// `name<<delimiter`.
    Nested,
    /// Neither.
    Neither,
}

impl Form {
    /// The form of a line: whichever of `=` and `<<` comes first.
    fn of(line: &str) -> Self {
        match (line.find('='), line.find("<<")) {
            (None, None) => Self::Neither,
            (Some(_), None) => Self::Plain,
            (Some(equals), Some(heredoc)) if equals < heredoc => Self::Plain,
            (None | Some(_), Some(_)) => Self::Nested,
        }
    }
}

impl Runner {
    /// `ReadLine` from the runner: up to the next line feed, `None` at the end.
    fn read_line(text: &str, index: &mut usize) -> Option<Read> {
        if *index >= text.len() {
            return None;
        }
        let original = *index;
        let rest = text.get(original..)?;
        let Some(offset) = rest.find('\n') else {
            *index = text.len();
            return Some(Read {
                line: rest.to_owned(),
                newline: false,
            });
        };
        let lf = original.checked_add(offset)?;
        *index = lf.checked_add(1)?;
        Some(Read {
            line: text.get(original..lf)?.to_owned(),
            newline: true,
        })
    }

    /// The entries of a `GITHUB_OUTPUT`-style file, or `None` on a throw.
    pub fn entries(text: &str) -> Option<Entries> {
        let mut index = 0;
        let mut entries = Vec::new();
        let mut current = Self::read_line(text, &mut index);
        while let Some(Read { line, .. }) = current {
            if !line.is_empty() {
                entries.push(Self::entry(text, &mut index, &line)?);
            }
            current = Self::read_line(text, &mut index);
        }
        Some(entries)
    }

    /// The entry a non-empty line starts.
    fn entry(
        text: &str,
        index: &mut usize,
        line: &str,
    ) -> Option<(String, String)> {
        match Form::of(line) {
            Form::Plain => {
                let (key, value) = line.split_once('=')?;
                Self::named(key)?;
                Some((key.to_owned(), value.to_owned()))
            }
            Form::Nested => {
                let (key, delimiter) = line.split_once("<<")?;
                if delimiter.is_empty() {
                    return None;
                }
                Self::named(key)?;
                let value = Self::heredoc(text, index, delimiter)?;
                Some((key.to_owned(), value))
            }
            Form::Neither => None,
        }
    }

    /// The name: the runner refuses it empty, and this port a NUL too.
    fn named(key: &str) -> Option<()> {
        (!key.is_empty() && !key.contains('\0')).then_some(())
    }

    /// The value of a heredoc, from the line after its start to the delimiter.
    fn heredoc(
        text: &str,
        index: &mut usize,
        delimiter: &str,
    ) -> Option<String> {
        let start = *index;
        let mut end = *index;
        let mut next = Self::read_line(text, index);
        loop {
            let Read { line, newline } = next?;
            if line == delimiter {
                break;
            }
            if !newline {
                return None;
            }
            end = index.checked_sub(1)?;
            next = Self::read_line(text, index);
        }
        let value = if end > start {
            text.get(start..end)?
        } else {
            ""
        };
        Some(value.to_owned())
    }

    /// A file's entries as names and values.
    pub fn pairs(file: &EntryFile) -> Entries {
        let entries = file.entries().iter();
        entries
            .map(|e| (e.name.to_string(), e.value.to_string()))
            .collect()
    }
}

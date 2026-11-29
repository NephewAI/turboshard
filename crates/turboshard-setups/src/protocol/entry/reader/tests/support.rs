//! A port of the runner's file-command parsing, to read the parsers against.

mod dictionary;
mod pieces;

use crate::protocol::EntryFile;

pub use self::dictionary::EntryDictionary;
pub use self::pieces::{FilePiece, LineEnding};

/// What `EnvFileKeyValuePairs` does with a file, from `FileCommandManager.cs`.
pub struct FileCommandRunner;

/// Names and values, in the order read.
pub type EntryPairs = Vec<(String, String)>;

/// A line read from the text, and whether a line feed ended it.
struct ReadLine {
    /// The line without its line feed.
    line: String,
    /// Whether it ended in one.
    newline: bool,
}

/// How a line starts an entry.
enum LineForm {
    /// `name=value`.
    Plain,
    /// `name<<delimiter`.
    Nested,
    /// Neither.
    Neither,
}

impl LineForm {
    /// The form of a line: whichever of `=` and `<<` comes first.
    fn classify_line(line: &str) -> Self {
        match (line.find('='), line.find("<<")) {
            (None, None) => Self::Neither,
            (Some(_), None) => Self::Plain,
            (Some(equals), Some(heredoc)) if equals < heredoc => Self::Plain,
            (None | Some(_), Some(_)) => Self::Nested,
        }
    }
}

impl FileCommandRunner {
    /// `ReadLine` from the runner: up to the next line feed, `None` at the end.
    fn read_line(text: &str, index: &mut usize) -> Option<ReadLine> {
        if *index >= text.len() {
            return None;
        }
        let original = *index;
        let rest = text.get(original..)?;
        let Some(offset) = rest.find('\n') else {
            *index = text.len();
            return Some(ReadLine {
                line: rest.to_owned(),
                newline: false,
            });
        };
        let lf = original.checked_add(offset)?;
        *index = lf.checked_add(1)?;
        Some(ReadLine {
            line: text.get(original..lf)?.to_owned(),
            newline: true,
        })
    }

    /// The entries of a `GITHUB_OUTPUT`-style file, or `None` on a throw.
    pub fn parse_entries(text: &str) -> Option<EntryPairs> {
        let mut index = 0;
        let mut entries = Vec::new();
        let mut current = Self::read_line(text, &mut index);
        while let Some(ReadLine { line, .. }) = current {
            if !line.is_empty() {
                entries.push(Self::build_entry(text, &mut index, &line)?);
            }
            current = Self::read_line(text, &mut index);
        }
        Some(entries)
    }

    /// The entry a non-empty line starts.
    fn build_entry(
        text: &str,
        index: &mut usize,
        line: &str,
    ) -> Option<(String, String)> {
        match LineForm::classify_line(line) {
            LineForm::Plain => {
                let (key, value) = line.split_once('=')?;
                Self::is_named(key)?;
                Some((key.to_owned(), value.to_owned()))
            }
            LineForm::Nested => {
                let (key, delimiter) = line.split_once("<<")?;
                if delimiter.is_empty() {
                    return None;
                }
                Self::is_named(key)?;
                let value = Self::build_heredoc(text, index, delimiter)?;
                Some((key.to_owned(), value))
            }
            LineForm::Neither => None,
        }
    }

    /// The name: the runner refuses it empty, and this port a NUL too.
    fn is_named(key: &str) -> Option<()> {
        (!key.is_empty() && !key.contains('\0')).then_some(())
    }

    /// The value of a heredoc, from the line after its start to the delimiter.
    fn build_heredoc(
        text: &str,
        index: &mut usize,
        delimiter: &str,
    ) -> Option<String> {
        let start = *index;
        let mut end = *index;
        let mut next = Self::read_line(text, index);
        loop {
            let ReadLine { line, newline } = next?;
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
    pub fn collect_pairs(file: &EntryFile) -> EntryPairs {
        let entries = file.file_entries().iter();
        entries
            .map(|e| (e.name.to_string(), e.value.clone()))
            .collect()
    }
}

//! This module ports the runner's parsing of file commands, so that the parsers
//! can be read against it.

mod dictionary;
mod pieces;

use crate::protocol::EntryFile;

pub(super) use self::dictionary::build_dictionary;
pub(super) use self::pieces::{FilePiece, LineEnding};

/// The names and values of the entries, in the order read.
pub(super) type EntryPairs = Vec<(String, String)>;

/// A line read from the text, and whether a line feed ended it.
struct ReadLine {
    /// The line without its line feed.
    line: String,
    /// Whether a line feed ended the line.
    newline: bool,
}

/// How a line starts an entry.
enum LineForm {
    /// The line is `name=value`.
    Plain,
    /// The line is `name<<delimiter`.
    Nested,
    /// The line is neither.
    Neither,
}

impl LineForm {
    /// Returns the form of a line, which is whichever of `=` and `<<` comes
    /// first.
    fn classify_line(line: &str) -> Self {
        match (line.find('='), line.find("<<")) {
            (None, None) => Self::Neither,
            (Some(_), None) => Self::Plain,
            (Some(equals), Some(heredoc)) if equals < heredoc => Self::Plain,
            (None | Some(_), Some(_)) => Self::Nested,
        }
    }
}

/// Reads a line like the runner does, up to the next line feed, or `None` at
/// the end.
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

/// Parses the entries of a `GITHUB_OUTPUT`-style file, or returns `None` when
/// the runner would throw.
pub(super) fn parse_entries(text: &str) -> Option<EntryPairs> {
    let mut index = 0;
    let mut entries = Vec::new();
    let mut current = read_line(text, &mut index);
    while let Some(ReadLine { line, .. }) = current {
        if !line.is_empty() {
            entries.push(build_entry(text, &mut index, &line)?);
        }
        current = read_line(text, &mut index);
    }
    Some(entries)
}

/// Reads the entry that a non-empty line starts.
fn build_entry(
    text: &str,
    index: &mut usize,
    line: &str,
) -> Option<(String, String)> {
    match LineForm::classify_line(line) {
        LineForm::Plain => {
            let (key, value) = line.split_once('=')?;
            is_named(key)?;
            Some((key.to_owned(), value.to_owned()))
        }
        LineForm::Nested => {
            let (key, delimiter) = line.split_once("<<")?;
            if delimiter.is_empty() {
                return None;
            }
            is_named(key)?;
            let value = build_heredoc(text, index, delimiter)?;
            Some((key.to_owned(), value))
        }
        LineForm::Neither => None,
    }
}

/// Checks the name, which the runner refuses when empty and this port also
/// refuses with a NUL, a `<` or a carriage return, as `EntryName` does.
fn is_named(key: &str) -> Option<()> {
    (!key.is_empty() && !key.contains(['\0', '<', '\r'])).then_some(())
}

/// Reads the value of a heredoc, from the line after its start to the
/// delimiter.
fn build_heredoc(
    text: &str,
    index: &mut usize,
    delimiter: &str,
) -> Option<String> {
    let start = *index;
    let mut end = *index;
    let mut next = read_line(text, index);
    loop {
        let ReadLine { line, newline } = next?;
        if line == delimiter {
            break;
        }
        if !newline {
            return None;
        }
        end = index.checked_sub(1)?;
        next = read_line(text, index);
    }
    let value = if end > start {
        text.get(start..end)?
    } else {
        ""
    };
    Some(value.to_owned())
}

/// Collects the entries of a file as names and values.
pub(super) fn collect_pairs(file: &EntryFile) -> EntryPairs {
    let entries = file.file_entries().iter();
    entries
        .map(|e| (e.name.to_string(), e.value.clone()))
        .collect()
}

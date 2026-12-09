//! This module ports the runner's parsing of file commands, so that the parsers
//! can be read against it.

use bolero_generator::TypeGenerator;
use std::fmt::Write as _;

use crate::protocol::EntryFile;

/// Builds the entries as the runner's dictionary keeps them, sorted.
pub(crate) fn build_dictionary(
    entries: &[(String, String)],
    ignore_case: bool,
) -> EntryPairs {
    let fold = |name: &str| -> String {
        if !ignore_case {
            return name.to_owned();
        }
        name.chars().map(uppercase_character).collect()
    };
    let mut kept: Vec<(String, String)> = Vec::new();
    for (key, value) in entries {
        let folded = fold(key);
        match kept.iter_mut().find(|(known, _)| fold(known) == folded) {
            Some(found) => found.1.clone_from(value),
            None => kept.push((key.clone(), value.clone())),
        }
    }
    kept.sort();
    kept
}

/// Upper-cases a character when the result is one character.
fn uppercase_character(character: char) -> char {
    let mut upper = character.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(single), None) => single,
        _ => character,
    }
}

/// # File Piece
///
/// One piece of a generated file, rendered with a chosen line ending.
#[derive(Debug, Clone, TypeGenerator)]
pub enum FilePiece {
    /// A `name=value` line.
    Pair(String, String),
    /// A `name<<delimiter` line with a body and the delimiter.
    Heredoc(String, String, Vec<String>),
    /// Any text.
    Raw(String),
}

/// # Line Ending
///
/// A line ending that a piece of a generated file uses.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub enum LineEnding {
    /// A line feed.
    Lf,
    /// A carriage return and a line feed.
    CrLf,
    /// No ending, which only the last piece may have.
    Bare,
}

impl LineEnding {
    /// Returns the text of the ending.
    const fn piece_text(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => "\r\n",
            Self::Bare => "",
        }
    }
}

impl FilePiece {
    /// Renders the piece as text, with each line ended by `ending`.
    fn render_with_ending(&self, ending: LineEnding) -> String {
        let end = ending.piece_text();
        match self {
            Self::Pair(name, value) => format!("{name}={value}{end}"),
            Self::Heredoc(name, delimiter, body) => {
                let mut text = format!("{name}<<{delimiter}{end}");
                for line in body {
                    write!(text, "{line}{end}").ok();
                }
                format!("{text}{delimiter}{end}")
            }
            Self::Raw(text) => format!("{text}{end}"),
        }
    }

    /// # Build File
    ///
    /// Builds the text of a file from pieces, each with its own line ending.
    pub fn build_file(pieces: &[(Self, LineEnding)]) -> String {
        pieces
            .iter()
            .map(|(piece, ending)| piece.render_with_ending(*ending))
            .collect()
    }
}

/// The names and values of the entries, in the order read.
pub(crate) type EntryPairs = Vec<(String, String)>;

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
pub(crate) fn parse_entries(text: &str) -> Option<EntryPairs> {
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
pub(crate) fn collect_pairs(file: &EntryFile) -> EntryPairs {
    let entries = file.file_entries().iter();
    entries
        .map(|e| (e.name.to_string(), e.value.clone()))
        .collect()
}

//! A port of the runner's file-command parsing, to read the real parsers against.

use std::fmt::Write as _;

use bolero_generator::TypeGenerator;

use crate::actions::protocol::{EntryFile, Message};

/// What `EnvFileKeyValuePairs` and `AddPathFileCommand` do with a file, from `FileCommandManager.cs`.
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

/// One piece of a generated file, rendered with a chosen line ending.
#[derive(Debug, Clone, TypeGenerator)]
pub enum Piece {
    /// `name=value`.
    Pair(Message, Message),
    /// `name<<delimiter`, a body and the delimiter.
    Heredoc(Message, Message, Vec<Message>),
    /// Whatever text.
    Raw(Message),
}

/// A line ending a generated file's piece uses.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub enum Ending {
    /// `\n`.
    Lf,
    /// `\r\n`.
    CrLf,
    /// Nothing, which only the last piece may get away with.
    Bare,
}

impl Ending {
    /// The text of the ending.
    const fn text(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => "\r\n",
            Self::Bare => "",
        }
    }
}

impl Piece {
    /// The piece as text, each line ended by `ending`.
    fn render(&self, ending: Ending) -> String {
        let end = ending.text();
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

    /// A file of pieces.
    pub fn file(pieces: &[(Self, Ending)]) -> String {
        pieces
            .iter()
            .map(|(piece, ending)| piece.render(*ending))
            .collect()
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

    /// The entries of a `GITHUB_OUTPUT`-style file, or `None` where the runner throws.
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
        let equals = line.find('=');
        let heredoc = line.find("<<");
        let plain = equals.is_some() && (heredoc.is_none() || equals < heredoc);
        let nested =
            heredoc.is_some() && (equals.is_none() || heredoc < equals);
        if plain {
            let (key, value) = line.split_once('=')?;
            Some((key.to_owned(), value.to_owned()))
        } else if nested {
            let (key, delimiter) = line.split_once("<<")?;
            if key.is_empty() || delimiter.is_empty() {
                return None;
            }
            let value = Self::heredoc(text, index, delimiter)?;
            Some((key.to_owned(), value))
        } else {
            None
        }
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

    /// An ordinal ignore-case dictionary of the entries, the first key's spelling kept.
    pub fn dictionary(
        entries: &[(String, String)],
        ignore_case: bool,
    ) -> Entries {
        let fold = |name: &str| -> String {
            if !ignore_case {
                return name.to_owned();
            }
            name.chars().map(Self::upper).collect()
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

    /// A file's entries as names and values.
    pub fn pairs(file: &EntryFile) -> Entries {
        let entries = file.entries().iter();
        entries
            .map(|e| (e.name.to_string(), e.value.to_string()))
            .collect()
    }

    /// A character upper-cased when that is one character.
    fn upper(character: char) -> char {
        let mut upper = character.to_uppercase();
        match (upper.next(), upper.next()) {
            (Some(single), None) => single,
            _ => character,
        }
    }

    /// The directories `AddPathFileCommand` prepends: `ReadAllLines`, blanks skipped, repeats moved to the end.
    pub fn directories(text: &str) -> Vec<String> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut lines = Vec::new();
        let mut current = String::new();
        let mut characters = text.chars().peekable();
        while let Some(character) = characters.next() {
            match character {
                '\r' | '\n' => {
                    if character == '\r' && characters.peek() == Some(&'\n') {
                        characters.next();
                    }
                    lines.push(std::mem::take(&mut current));
                }
                other => current.push(other),
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
        let mut prepend: Vec<String> = Vec::new();
        for line in lines.into_iter().filter(|line| !line.is_empty()) {
            prepend.retain(|known| *known != line);
            prepend.push(line);
        }
        prepend
    }
}

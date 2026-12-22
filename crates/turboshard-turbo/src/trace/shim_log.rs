//! The lines that the preload shim writes, and the count of programs that it
//! must have seen.

use std::fmt::{self, Write as _};
use std::str::FromStr;

use bolero_generator::TypeGenerator;

use super::probe::AccessKind;

/// What one line of a shim log says happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub(super) enum ShimKind {
    /// A path was opened for reading, probed, or had its link read.
    Observe,
    /// A path was opened for writing.
    Write,
    /// A directory was listed.
    List,
    /// Git's index was opened by a program that lists the tracked files below
    /// a directory.
    ListTracked,
    /// A program is about to start.
    Exec,
    /// The start of a program failed.
    ExecFailed,
    /// A program with no loader is about to start. The filter sees its calls,
    /// so it needs no announcement.
    StaticStart,
    /// The start of such a program failed.
    StaticFailed,
    /// A process that loaded the shim announces itself.
    Announce,
    /// Something happened that the shim could not see.
    Unseen,
}

/// Each letter a log line may open with, and the kind it means; the shim
/// writes a letter for each kind of observation, and all of them mean the
/// same here.
const LETTERS: [(char, ShimKind); 14] = [
    ('o', ShimKind::Observe),
    ('s', ShimKind::Observe),
    ('a', ShimKind::Observe),
    ('l', ShimKind::Observe),
    ('r', ShimKind::Observe),
    ('w', ShimKind::Write),
    ('d', ShimKind::List),
    ('i', ShimKind::ListTracked),
    ('x', ShimKind::Exec),
    ('F', ShimKind::ExecFailed),
    ('S', ShimKind::StaticStart),
    ('T', ShimKind::StaticFailed),
    ('p', ShimKind::Announce),
    ('U', ShimKind::Unseen),
];

impl ShimKind {
    /// The first letter that opens a line of this kind.
    fn to_letter(self) -> char {
        LETTERS
            .iter()
            .find(|(_, kind)| *kind == self)
            .map_or('U', |(letter, _)| *letter)
    }

    /// Reads the kind a line's letter names.
    fn from_letter(letter: char) -> Option<Self> {
        LETTERS
            .iter()
            .find(|(known, _)| *known == letter)
            .map(|(_, kind)| *kind)
    }

    /// How the kind touches its path, or `None` for a line that touches none.
    pub(super) const fn to_access(self) -> Option<AccessKind> {
        match self {
            Self::Observe => Some(AccessKind::Observe),
            Self::Write => Some(AccessKind::Write),
            Self::List => Some(AccessKind::List),
            Self::ListTracked => Some(AccessKind::ListTracked),
            Self::Exec => Some(AccessKind::Execute),
            Self::ExecFailed
            | Self::StaticStart
            | Self::StaticFailed
            | Self::Announce
            | Self::Unseen => None,
        }
    }
}

/// One line of a shim log.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub(super) struct ShimLine {
    /// What happened.
    pub(super) kind: ShimKind,
    /// The absolute path it happened to.
    pub(super) path: String,
}

impl fmt::Display for ShimLine {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} ", self.kind.to_letter())?;
        self.path.chars().try_for_each(|c| match c {
            '\n' => formatter.write_str("\\n"),
            '\r' => formatter.write_str("\\r"),
            '\\' => formatter.write_str("\\\\"),
            other => formatter.write_char(other),
        })
    }
}

/// A line that is not a kind letter, a space and a path.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("unreadable shim log line")]
pub(super) struct UnreadableLine;

impl FromStr for ShimLine {
    type Err = UnreadableLine;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let mut chars = line.chars();
        chars
            .next()
            .and_then(ShimKind::from_letter)
            .zip(chars.next().filter(|space| *space == ' '))
            .map(|(kind, _)| Self {
                kind,
                path: unescape_path(chars.as_str()),
            })
            .ok_or(UnreadableLine)
    }
}

/// Undoes the shim's escapes of a newline, a carriage return and a backslash.
fn unescape_path(text: &str) -> String {
    let mut chars = text.chars();
    std::iter::from_fn(|| {
        chars.next().map(|c| match (c, c == '\\') {
            (_, true) => match chars.next() {
                Some('n') => '\n',
                Some('r') => '\r',
                Some(other) => other,
                None => '\\',
            },
            (other, false) => other,
        })
    })
    .collect()
}

#[cfg(test)]
mod shim_log_tests;

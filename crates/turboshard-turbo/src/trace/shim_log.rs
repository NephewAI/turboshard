//! The lines that the preload shim writes, and the count of programs that it
//! must have seen.

use std::fmt;
use std::str::FromStr;

use bolero_generator::TypeGenerator;

use super::probe::AccessKind;

/// What one line of a shim log says happened.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator,
)]
pub(super) enum ShimKind {
    /// A path was opened for reading, probed, or had its link read.
    Observe,
    /// A path was opened for writing.
    Write,
    /// A directory was listed.
    List,
    /// A program is about to start.
    Exec,
    /// The start of a program failed.
    ExecFailed,
    /// A process that loaded the shim announces itself.
    Announce,
    /// Something happened that the shim could not see.
    Unseen,
}

impl ShimKind {
    /// The letter that opens a line of this kind.
    const fn to_letter(self) -> char {
        match self {
            Self::Observe => 'o',
            Self::Write => 'w',
            Self::List => 'd',
            Self::Exec => 'x',
            Self::ExecFailed => 'F',
            Self::Announce => 'p',
            Self::Unseen => 'U',
        }
    }

    /// Reads the kind a line's letter names. The shim writes a letter for
    /// each kind of observation, and all of them mean the same here.
    const fn from_letter(letter: char) -> Option<Self> {
        match letter {
            'o' | 's' | 'a' | 'l' | 'r' => Some(Self::Observe),
            'w' => Some(Self::Write),
            'd' => Some(Self::List),
            'x' => Some(Self::Exec),
            'F' => Some(Self::ExecFailed),
            'p' => Some(Self::Announce),
            'U' => Some(Self::Unseen),
            _ => None,
        }
    }

    /// How the kind touches its path, or `None` for a line that touches none.
    pub(super) const fn to_access(self) -> Option<AccessKind> {
        match self {
            Self::Observe => Some(AccessKind::Observe),
            Self::Write => Some(AccessKind::Write),
            Self::List => Some(AccessKind::List),
            Self::Exec => Some(AccessKind::Execute),
            Self::ExecFailed | Self::Announce | Self::Unseen => None,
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
        write!(formatter, "{} {}", self.kind.to_letter(), self.path)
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
                path: chars.as_str().to_owned(),
            })
            .ok_or(UnreadableLine)
    }
}

/// The programs a task started and the processes that announced themselves.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct ProgramTally {
    /// The programs that processes asked to start.
    started: usize,
    /// The starts that failed.
    failed: usize,
    /// The processes that announced themselves.
    announced: usize,
}

impl ProgramTally {
    /// Counts the line, if it is about programs.
    pub(super) fn count_line(self, line: &ShimLine) -> Self {
        match line.kind {
            ShimKind::Exec => Self {
                started: self.started.saturating_add(1),
                ..self
            },
            ShimKind::ExecFailed => Self {
                failed: self.failed.saturating_add(1),
                ..self
            },
            ShimKind::Announce => Self {
                announced: self.announced.saturating_add(1),
                ..self
            },
            ShimKind::Observe
            | ShimKind::Write
            | ShimKind::List
            | ShimKind::Unseen => self,
        }
    }

    /// How many processes ran without announcing themselves. The task's own
    /// process and each program that started successfully should have.
    pub(super) const fn count_silent(self) -> usize {
        self.started
            .saturating_sub(self.failed)
            .saturating_add(1)
            .saturating_sub(self.announced)
    }
}

#[cfg(test)]
mod shim_log_tests;

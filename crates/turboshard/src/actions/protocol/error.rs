//! What goes wrong writing to or reading the runner's protocols.

use std::fmt::{self, Display};
use std::io;

use bolero_generator::TypeGenerator;

use super::position::Line;
use super::text::{EntryName, EntryNameError, Message};
use crate::exit::{Classified, Exit};

/// One of the runner's files that file commands go to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerFile {
    /// `GITHUB_OUTPUT`.
    Output,
    /// `GITHUB_STEP_SUMMARY`.
    Summary,
    /// `GITHUB_PATH`.
    Path,
}

/// Something wrong writing to or reading the runner's protocols.
#[derive(Debug, thiserror::Error)]
pub enum ProtocolError {
    /// A write or open failed.
    #[error("couldn't write to the runner's files or log")]
    Io(#[from] io::Error),
    /// An output's value didn't serialize.
    #[error("couldn't serialize an output as JSON")]
    Json(#[from] serde_json::Error),
    /// A line that should be a workflow command isn't.
    #[error("`{line}` is not a workflow command")]
    NotACommand {
        /// The line.
        line: Message,
    },
    /// A command's property isn't one the runner reads.
    #[error(
        "`{property}` is not a property of a workflow command, \
         or its value isn't right"
    )]
    BadProperty {
        /// The property as written.
        property: Message,
    },
    /// A line of a file command's file is neither entry form.
    #[error(
        "line {line}: `{text}` is neither `name=value` nor `name<<DELIMITER`"
    )]
    BadEntry {
        /// Its line number.
        line: Line,
        /// The line.
        text: Message,
    },
    /// A heredoc's closing delimiter never comes.
    #[error(
        "the value of `{name}` never ends: no later line holds its delimiter"
    )]
    Unterminated {
        /// The entry that was open.
        name: EntryName,
    },
    /// A name that no entry can have.
    #[error(transparent)]
    Name(#[from] EntryNameError),
    /// A directory for `GITHUB_PATH` that a one-line file can't hold.
    #[error("a directory for the path file must be text without line breaks")]
    BadPath,
    /// The runner didn't set the variable naming a file.
    #[error("{file} isn't set: this isn't a GitHub Actions step")]
    NoFile {
        /// The file that is missing.
        file: RunnerFile,
    },
}

impl Display for RunnerFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Output => "GITHUB_OUTPUT",
            Self::Summary => "GITHUB_STEP_SUMMARY",
            Self::Path => "GITHUB_PATH",
        })
    }
}

impl Classified for ProtocolError {
    fn exit(&self) -> Exit {
        match self {
            Self::NoFile { .. } => Exit::Config,
            Self::Io(_)
            | Self::Name(_)
            | Self::Json(_)
            | Self::NotACommand { .. }
            | Self::BadProperty { .. }
            | Self::BadEntry { .. }
            | Self::Unterminated { .. }
            | Self::BadPath => Exit::Other,
        }
    }
}

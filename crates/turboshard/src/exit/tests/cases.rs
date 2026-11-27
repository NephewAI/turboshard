//! The classified errors the exit properties generate.

use std::io;

use bolero_generator::TypeGenerator;

use crate::actions::protocol::{Message, ProtocolError, RunnerFile};
use crate::commands::{CommandError, GateError, InstallError};
use crate::environment::{EnvironmentError, InputError, VarNames};
use crate::exit::panicked::Panicked;
use crate::exit::{Classified, Exit, Failure, Location};
use crate::logging::LoggingError;

/// A classified error that exits 2.
#[derive(Debug, Clone, TypeGenerator)]
pub enum ConfigCase {
    /// An input error.
    NoCommand,
    /// Another input error.
    UnknownCommand(String),
    /// A gate error.
    NothingToJudge,
    /// An environment error.
    Missing,
    /// A runner file that isn't set, outside Actions.
    NoFile(RunnerFile),
    /// Install failing on a missing runner file.
    InstallNoFile(RunnerFile),
}

/// A classified error that exits 70.
#[derive(Debug, Clone, TypeGenerator)]
pub enum OtherCase {
    /// A command that isn't built.
    NotBuilt(Message),
    /// An install error.
    BadBinaryPath,
    /// A runner file that is set, then fails.
    Unwritable,
    /// A line that isn't a command.
    NotACommand(Message),
    /// A second logging setup.
    Reports,
    /// A panic.
    Panicked(Message),
}

/// A classified error, grouped by the exit it should get.
#[derive(Debug, Clone, TypeGenerator)]
pub enum Case {
    /// Exits 2.
    Config(ConfigCase),
    /// Exits 70.
    Other(OtherCase),
}

/// A classified error whose text is whatever a case says.
#[derive(Debug, Clone, thiserror::Error, TypeGenerator)]
#[error("{text}")]
pub struct Loud {
    /// What it says.
    pub text: Message,
}

/// A classified error that knows its place in a file.
#[derive(Debug, Clone, thiserror::Error, TypeGenerator)]
#[error("located")]
pub struct Located {
    /// Where it comes from.
    pub at: Location,
}

impl Classified for Loud {
    fn exit(&self) -> Exit {
        Exit::NoPool
    }
}

impl Classified for Located {
    fn exit(&self) -> Exit {
        Exit::Config
    }

    fn location(&self) -> Option<Location> {
        Some(self.at.clone())
    }
}

impl ConfigCase {
    /// The failure for this case.
    pub fn failure(&self) -> Failure {
        match self {
            Self::NoCommand => InputError::NoCommand.into(),
            Self::UnknownCommand(given) => InputError::UnknownCommand {
                given: given.as_str().into(),
            }
            .into(),
            Self::NothingToJudge => GateError::NothingToJudge.into(),
            Self::Missing => EnvironmentError::Missing {
                names: VarNames(vec!["GITHUB_SHA".into()]),
            }
            .into(),
            Self::NoFile(file) => ProtocolError::NoFile { file: *file }.into(),
            Self::InstallNoFile(file) => {
                InstallError::Protocol(ProtocolError::NoFile { file: *file })
                    .into()
            }
        }
    }
}

impl OtherCase {
    /// The failure for this case.
    pub fn failure(&self) -> Failure {
        match self {
            Self::NotBuilt(what) => {
                CommandError::NotBuilt { what: what.clone() }.into()
            }
            Self::BadBinaryPath => InstallError::BadBinaryPath.into(),
            Self::Unwritable => {
                ProtocolError::Io(io::Error::other("full")).into()
            }
            Self::NotACommand(line) => {
                ProtocolError::NotACommand { line: line.clone() }.into()
            }
            Self::Reports => LoggingError::Reports(eyre::InstallError).into(),
            Self::Panicked(message) => {
                Panicked::new(message.to_string()).into()
            }
        }
    }
}

impl Case {
    /// The failure for this case and the exit it gets.
    pub fn failure(&self) -> (Failure, Exit) {
        match self {
            Self::Config(case) => (case.failure(), Exit::Config),
            Self::Other(case) => (case.failure(), Exit::Other),
        }
    }
}

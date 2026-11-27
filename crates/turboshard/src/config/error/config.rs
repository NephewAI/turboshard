//! The config file couldn't be used.

use std::io;

use turboshard_plan::{List, ProfileName};

use super::guess::Guess;
use super::place::Place;
use super::problems::Problems;
use super::said::Said;
use crate::actions::protocol::{Message, SourcePath};
use crate::config::resolve::{Locator, Side};
use crate::config::span::KeyPath;
use crate::exit::{Classified, Exit, Location};

/// The config file couldn't be used.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The file couldn't be read.
    #[error("couldn't read {path}: {source}")]
    Read {
        /// The file.
        path: SourcePath,
        /// What the system said.
        source: io::Error,
    },
    /// The YAML doesn't parse, or a key or value has the wrong shape.
    #[error("{message}, at {at}")]
    Syntax {
        /// What is wrong.
        message: Message,
        /// Where.
        at: Place,
        /// What to change, when we can tell.
        fix: Option<Message>,
    },
    /// Names that point at nothing.
    #[error("{0}")]
    Unresolved(Problems),
    /// The `profile` input names no profile.
    #[error("profile `{name}` isn't in the config")]
    UnknownProfile {
        /// The name.
        name: ProfileName,
        /// The closest profile.
        near: Option<ProfileName>,
        /// Every profile there is.
        known: List<ProfileName>,
    },
}

impl ConfigError {
    /// What to change, as advice for the report.
    #[must_use]
    pub fn suggestion(&self) -> Option<Message> {
        match self {
            Self::Read { .. } => None,
            Self::Syntax { fix, .. } => fix.clone(),
            Self::Unresolved(Problems(problems)) => {
                let lines: Vec<String> = problems
                    .iter()
                    .map(|each| each.suggestion().as_ref().to_owned())
                    .collect();
                (!problems.is_empty()).then(|| Message::from(lines.join("\n")))
            }
            Self::UnknownProfile { near, known, .. } => {
                let guess = Guess(near);
                Some(Message::from(format!("{guess}Profiles: {known}")))
            }
        }
    }

    /// A problem at a line and column, as the file's error.
    pub(in crate::config) fn at_marker(
        path: &SourcePath,
        line: usize,
        column: usize,
        message: &str,
    ) -> Self {
        Self::Syntax {
            message: Message::from(message),
            at: Place::counted(path, line, column),
            fix: None,
        }
    }

    /// A value of the wrong shape: at its key, with serde's reason.
    pub(in crate::config) fn shape(
        at: &Locator<'_>,
        error: &serde_path_to_error::Error<serde_yaml_ng::Error>,
    ) -> Self {
        let mut path = KeyPath::from(error.path());
        let said = Said::of(&error.inner().to_string());
        let deeper = said.given().map(|given| path.key(given));
        if let Some(deeper) =
            deeper.filter(|deeper| at.spans.get(deeper).is_some())
        {
            path = deeper;
        }
        let place = at.place(&path, Side::Key);
        let message = if path.last().is_some() {
            format!("{path}: {}", said.message)
        } else {
            said.message.as_ref().to_owned()
        };
        Self::Syntax {
            fix: said.suggestion(),
            message: Message::from(message),
            at: place,
        }
    }
}

impl Classified for ConfigError {
    fn exit(&self) -> Exit {
        Exit::Config
    }

    fn location(&self) -> Option<Location> {
        match self {
            Self::Syntax { at, .. } => Some(at.0.clone()),
            Self::Unresolved(Problems(problems)) => {
                problems.first().map(|first| first.at().0.clone())
            }
            Self::Read { .. } | Self::UnknownProfile { .. } => None,
        }
    }
}

//! Everything that can be wrong with the config file, with where and the fix.

use std::fmt;
use std::io;

use turboshard_plan::{CapName, List, PoolName, ProfileName};

use super::nearest::{Nearest, Word};
use super::resolve::{Locator, Side};
use super::span::{KeyPath, Segment};
use crate::actions::protocol::{Column, Line, Message, SourcePath};
use crate::exit::{Classified, Exit, Location};

/// A position as `file:line:column`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place(pub Location);

/// Which of a pool's lists a name was in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolList {
    /// `has`.
    Has,
    /// `refuses`.
    Refuses,
}

/// One name in the config that points at nothing, or a part that is missing.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ResolveError {
    /// A pool's `has` or `refuses` names no capability.
    #[error(
        "unknown capability `{name}` in `{list}` of pool `{pool}`, at {at}"
    )]
    UnknownCapability {
        /// The list it was in.
        list: PoolList,
        /// The pool.
        pool: PoolName,
        /// The name.
        name: CapName,
        /// The closest known name.
        near: Option<CapName>,
        /// Every capability there is.
        known: List<CapName>,
        /// Where it is written.
        at: Place,
    },
    /// A profile names a pool that doesn't exist.
    #[error(
        "profile `{profile}` names pool `{name}`, which isn't defined, at {at}"
    )]
    UnknownPool {
        /// The profile.
        profile: ProfileName,
        /// The name.
        name: PoolName,
        /// The closest pool.
        near: Option<PoolName>,
        /// Every pool there is.
        known: List<PoolName>,
        /// Where it is written.
        at: Place,
    },
    /// A profile with no pools.
    #[error("profile `{profile}` lists no pools, at {at}")]
    EmptyProfile {
        /// The profile.
        profile: ProfileName,
        /// Where it is written.
        at: Place,
    },
    /// No pool at all.
    #[error("the config defines no pools, at {at}")]
    NoPools {
        /// Where `pools` is.
        at: Place,
    },
    /// No tasks to run.
    #[error("`turbo.tasks` lists no tasks, at {at}")]
    NoTasks {
        /// Where `tasks` is.
        at: Place,
    },
}

/// Every problem the names in a config have, reported together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problems(pub Vec<ResolveError>);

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

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Location { file, line, column } = &self.0;
        write!(f, "{file}:{}:{}", line.0, column.0)
    }
}

impl fmt::Display for PoolList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Has => "has",
            Self::Refuses => "refuses",
        })
    }
}

impl fmt::Display for Problems {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.as_slice() {
            [only] => only.fmt(f),
            many => {
                write!(f, "{} problems in the config", many.len())?;
                many.iter().try_for_each(|each| write!(f, "\n  - {each}"))
            }
        }
    }
}

impl ResolveError {
    /// Where the problem is.
    #[must_use]
    pub fn at(&self) -> &Place {
        match self {
            Self::UnknownCapability { at, .. }
            | Self::UnknownPool { at, .. }
            | Self::EmptyProfile { at, .. }
            | Self::NoPools { at }
            | Self::NoTasks { at } => at,
        }
    }

    /// What to change.
    #[must_use]
    pub fn suggestion(&self) -> Message {
        Message::from(match self {
            Self::UnknownCapability {
                name, near, known, ..
            } => {
                let guess = near.as_ref().map_or_else(String::new, |near| {
                    format!("did you mean `{near}`? ")
                });
                format!(
                    "{guess}Known capabilities: {known}; to add `{name}`, define it under `capabilities`"
                )
            }
            Self::UnknownPool { near, known, .. } => {
                let guess = near.as_ref().map_or_else(String::new, |near| {
                    format!("did you mean `{near}`? ")
                });
                format!("{guess}Pools: {known}")
            }
            Self::EmptyProfile { profile, .. } => format!(
                "list a pool in `{profile}`, or remove it; with no `default` profile, every pool is in the default"
            ),
            Self::NoPools { .. } => String::from(
                "add one under `pools`, such as `ubuntu: { runs-on: ubuntu-latest }`",
            ),
            Self::NoTasks { .. } => String::from(
                "list what you would pass to `turbo run`, such as `tasks: [build, test]`",
            ),
        })
    }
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
                let guess = near.as_ref().map_or_else(String::new, |near| {
                    format!("did you mean `{near}`? ")
                });
                Some(Message::from(format!("{guess}Profiles: {known}")))
            }
        }
    }

    /// A problem at a line and column, as the file's error.
    pub(super) fn at_marker(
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
    pub(super) fn shape(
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

impl Place {
    /// A line and column counted from 1.
    pub(super) fn counted(
        path: &SourcePath,
        line: usize,
        column: usize,
    ) -> Self {
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        Self(Location {
            file: path.clone(),
            line: Line(count(line)),
            column: Column(count(column)),
        })
    }
}

/// What serde said, without its position.
struct Said {
    /// The message without its position and path.
    message: Message,
    /// The key serde says is unknown, if it does.
    given: Option<String>,
}

/// Where serde puts the position in a message.
const POSITION: &str = " at line ";

/// How serde starts a complaint about a misspelt key or variant.
const UNKNOWN: &str = "unknown ";

impl Said {
    /// Cuts the path and position off a message.
    fn of(text: &str) -> Self {
        let bare = text.rsplit_once(POSITION).map_or(text, |(bare, _)| bare);
        let bare = Self::unprefixed(bare);
        let given = bare
            .strip_prefix(UNKNOWN)
            .and_then(|named| named.split('`').nth(1))
            .map(str::to_owned);
        Self {
            message: Message::from(bare),
            given,
        }
    }

    /// Cuts the `path: ` that `serde_yaml_ng` puts on a message.
    fn unprefixed(text: &str) -> &str {
        match text.split_once(": ") {
            Some((head, rest)) if !head.contains([' ', '`']) => rest,
            _ => text,
        }
    }

    /// The unknown key, as a path segment.
    fn given(&self) -> Option<Segment> {
        self.given.clone().map(Segment::from)
    }

    /// For an unknown key, did you mean the nearest of the expected ones.
    fn suggestion(&self) -> Option<Message> {
        let text = self.message.as_ref();
        let named = text.split_once(UNKNOWN)?.1;
        let mut quoted = named.split('`').skip(1).step_by(2);
        let given = quoted.next()?;
        let near = Nearest::of(Word(given), quoted.map(Word))?;
        Some(Message::from(format!("did you mean `{}`?", near.0)))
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

#[cfg(test)]
mod tests;

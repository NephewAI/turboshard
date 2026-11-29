//! A name in the config that points at nothing.

use std::fmt;

use turboshard_plan::CommaList;

use crate::config::text::config_text;

use super::guess::Guess;
use crate::actions::protocol::Message;
use crate::actions::protocol::SourcePlace;

/// What a name in the config should have named.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NameKind {
    /// A capability.
    Capability,
    /// A pool.
    Pool,
}

impl fmt::Display for NameKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Capability => "capability",
            Self::Pool => "pool",
        })
    }
}

config_text!(
    /// A name written in the config.
    WrittenName
);

config_text!(
    /// Where in the config a name was used, such as "in profile `ci`".
    Usage
);

/// A name in the config that points at nothing.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown {kind} `{name}` {within}, at {at}")]
pub struct UnknownName {
    /// What it should have named.
    pub kind: NameKind,
    /// The name.
    pub name: WrittenName,
    /// Where in the config it was used, such as "in profile `ci`".
    pub within: Usage,
    /// The closest known name.
    pub near: Option<WrittenName>,
    /// Every name there is.
    pub known: CommaList<WrittenName>,
    /// Where it is written.
    pub at: SourcePlace,
}

impl UnknownName {
    /// What to change.
    #[must_use]
    pub fn suggestion(&self) -> Message {
        let Self {
            kind, name, known, ..
        } = self;
        let guess = Guess(&self.near);
        Message::from(match kind {
            NameKind::Capability => format!(
                "{guess}Known capabilities: {known}; \
                 to add `{name}`, define it under `capabilities`"
            ),
            NameKind::Pool => format!("{guess}Pools: {known}"),
        })
    }
}

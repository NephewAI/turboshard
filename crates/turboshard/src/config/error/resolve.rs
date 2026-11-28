//! A name in the config that points at nothing, or a part that is missing.

use std::fmt;

use turboshard_plan::{CapName, CommaList, PoolName, ProfileName};

use super::guess::Guess;
use crate::actions::protocol::Message;
use crate::exit::Location;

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
        known: CommaList<CapName>,
        /// Where it is written.
        at: Location,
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
        known: CommaList<PoolName>,
        /// Where it is written.
        at: Location,
    },
}

impl fmt::Display for PoolList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Has => "has",
            Self::Refuses => "refuses",
        })
    }
}

impl ResolveError {
    /// Where the problem is.
    #[must_use]
    pub fn at(&self) -> &Location {
        match self {
            Self::UnknownCapability { at, .. }
            | Self::UnknownPool { at, .. } => at,
        }
    }

    /// What to change.
    #[must_use]
    pub fn suggestion(&self) -> Message {
        Message::from(match self {
            Self::UnknownCapability {
                name, near, known, ..
            } => {
                let guess = Guess(near);
                format!(
                    "{guess}Known capabilities: {known}; \
                     to add `{name}`, define it under `capabilities`"
                )
            }
            Self::UnknownPool { near, known, .. } => {
                format!("{}Pools: {known}", Guess(near))
            }
        })
    }
}

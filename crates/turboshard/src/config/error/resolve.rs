//! A name in the config that points at nothing, or a part that is missing.

use std::fmt;

use turboshard_plan::{CapName, List, PoolName, ProfileName};

use super::guess::Guess;
use super::place::Place;
use crate::actions::protocol::Message;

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
                let guess = Guess(near);
                format!(
                    "{guess}Known capabilities: {known}; \
                     to add `{name}`, define it under `capabilities`"
                )
            }
            Self::UnknownPool { near, known, .. } => {
                format!("{}Pools: {known}", Guess(near))
            }
            Self::EmptyProfile { profile, .. } => format!(
                "list a pool in `{profile}`, or remove it; \
                 with no `default` profile, every pool is in the default"
            ),
            Self::NoPools { .. } => String::from(
                "add one under `pools`, \
                 such as `ubuntu: { runs-on: ubuntu-latest }`",
            ),
            Self::NoTasks { .. } => String::from(
                "list what you would pass to `turbo run`, \
                 such as `tasks: [build, test]`",
            ),
        })
    }
}

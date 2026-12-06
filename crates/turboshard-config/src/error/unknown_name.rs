//! A name in the config that points at nothing, and what it should have named.

use std::fmt;

use itertools::Itertools;

use super::did_you_mean::DidYouMean;
use crate::source_place::SourcePlace;

/// What a name in the config should have named.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NameKind {
    /// A capability.
    Capability,
    /// A pool.
    Pool,
    /// An overlay.
    Overlay,
}

impl fmt::Display for NameKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Capability => "capability",
            Self::Pool => "pool",
            Self::Overlay => "overlay",
        })
    }
}

/// A name in the config that points at nothing.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown {kind} `{name}` {used_in}, at {at}")]
pub struct UnknownNameError {
    /// What it should have named.
    pub kind: NameKind,
    /// The name.
    pub name: String,
    /// Where in the config it was used, such as "in profile `ci`".
    pub used_in: String,
    /// The closest known name.
    pub near: Option<String>,
    /// Every name there is.
    pub known: Vec<String>,
    /// Where it is written.
    pub at: SourcePlace,
}

impl UnknownNameError {
    /// What to change.
    #[must_use]
    pub fn suggestion_text(&self) -> String {
        let Self {
            kind, name, known, ..
        } = self;
        let guess = DidYouMean(&self.near);
        match kind {
            NameKind::Capability => format!(
                "{guess}Known capabilities: {}; \
                 to add `{name}`, define it under `capabilities`",
                known.iter().join(", ")
            ),
            NameKind::Pool => {
                format!("{guess}Pools: {}", known.iter().join(", "))
            }
            NameKind::Overlay => format!(
                "{guess}Overlays: {}; \
                 to add `{name}`, define it under `overlays`",
                known.iter().join(", ")
            ),
        }
    }
}

//! The [`TaskTag`] type: a turbo tag read for its `needs:`, `pool:` and `env:`
//! prefixes.

use std::fmt;
use std::str::FromStr;

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde_with::{DeserializeFromStr, SerializeDisplay};

use crate::names::{CapName, OverlayName, PoolName, TagText};

/// # Task Tag
///
/// A tag on a task or on its package in `turbo.json`. The prefixes `needs:`,
/// `pool:` and `env:` carry meaning for the planner, and any other tag is kept
/// as plain text.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{CapName, TaskTag};
///
/// let tag: TaskTag = "needs:browser".parse().unwrap();
/// assert_eq!(tag, TaskTag::Needs(CapName::from("browser")));
/// assert_eq!(tag.to_string(), "needs:browser");
/// ```
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    JsonSchema,
    TypeGenerator,
    SerializeDisplay,
    DeserializeFromStr,
)]
#[schemars(with = "String")]
pub enum TaskTag {
    /// A `needs:<capability>` tag, which says the task needs a capability.
    Needs(CapName),
    /// A `pool:<name>` tag, which pins the task to a pool.
    Pool(PoolName),
    /// An `env:<overlay>` tag, which gives the task an overlay's environment.
    Env(OverlayName),
    /// A tag with none of those prefixes.
    Other(TagText),
}

/// The prefix of a `needs:` tag.
const NEEDS: &str = "needs:";
/// The prefix of a `pool:` tag.
const POOL: &str = "pool:";
/// The prefix of an `env:` tag.
const ENV: &str = "env:";

impl FromStr for TaskTag {
    type Err = std::convert::Infallible;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Ok(if let Some(name) = raw.strip_prefix(NEEDS) {
            Self::Needs(CapName::from(name))
        } else if let Some(name) = raw.strip_prefix(POOL) {
            Self::Pool(PoolName::from(name))
        } else if let Some(name) = raw.strip_prefix(ENV) {
            Self::Env(OverlayName::from(name))
        } else {
            Self::Other(TagText::from(raw))
        })
    }
}

impl From<String> for TaskTag {
    fn from(raw: String) -> Self {
        let Ok(tag) = raw.parse();
        tag
    }
}

impl fmt::Display for TaskTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Needs(name) => write!(f, "{NEEDS}{name}"),
            Self::Pool(name) => write!(f, "{POOL}{name}"),
            Self::Env(name) => write!(f, "{ENV}{name}"),
            Self::Other(text) => text.fmt(f),
        }
    }
}

#[cfg(test)]
mod tag_tests;

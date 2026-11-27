//! Turborepo tags, read for their `needs:`, `pool:` and `env:` prefixes.

use std::fmt;
use std::str::FromStr;

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{CapName, OverlayName, PoolName, TagText};

/// A task or package tag.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{CapName, Tag};
///
/// let tag: Tag = "needs:browser".parse().unwrap();
/// assert_eq!(tag, Tag::Needs(CapName::from("browser")));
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
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(from = "String", into = "String")]
#[schemars(with = "String")]
pub enum Tag {
    /// `needs:<capability>`: the task needs a capability.
    Needs(CapName),
    /// `pool:<name>`: the task is pinned to a pool.
    Pool(PoolName),
    /// `env:<overlay>`: the task gets an overlay's environment.
    Env(OverlayName),
    /// Any other tag.
    Other(TagText),
}

/// The prefix of a `needs:` tag.
const NEEDS: &str = "needs:";
/// The prefix of a `pool:` tag.
const POOL: &str = "pool:";
/// The prefix of an `env:` tag.
const ENV: &str = "env:";

impl FromStr for Tag {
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

impl From<String> for Tag {
    fn from(raw: String) -> Self {
        let Ok(tag) = raw.parse();
        tag
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Needs(name) => write!(f, "{NEEDS}{name}"),
            Self::Pool(name) => write!(f, "{POOL}{name}"),
            Self::Env(name) => write!(f, "{ENV}{name}"),
            Self::Other(text) => text.fmt(f),
        }
    }
}

impl From<Tag> for String {
    fn from(tag: Tag) -> Self {
        tag.to_string()
    }
}

#[cfg(test)]
mod tests;

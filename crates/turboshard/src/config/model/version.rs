//! The config's version.

use std::fmt;

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::de;
use serde::{Deserialize, Deserializer, Serialize};

/// The config's version, which is 1.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema, TypeGenerator,
)]
#[serde(transparent)]
pub struct Version(
    #[generator(1..=1u8)]
    #[schemars(range(min = 1, max = 1))]
    pub u8,
);

/// The ways a version is wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the version must be 1, the only version there is")]
pub struct VersionError;

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        match u8::deserialize(de)? {
            1 => Ok(Self(1)),
            _ => Err(de::Error::custom(VersionError)),
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

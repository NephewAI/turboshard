//! The [`NoStrays`] marker that rejects unknown keys in a flattened serde
//! struct.

use std::fmt;

use bolero_generator::TypeGenerator;
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

/// # Unknown Key Guard
///
/// A field to flatten into an object whose other keys come from other flattened
/// fields. Deserializing fails with an `unknown field` error when any key
/// remains that nothing else took.
///
/// # Examples
///
/// ```
/// use serde::Deserialize;
/// use turboshard_plan::NoStrays;
///
/// #[derive(Deserialize)]
/// struct Rule {
///     name: String,
///     #[serde(flatten)]
///     _strays: NoStrays,
/// }
///
/// assert!(serde_json::from_str::<Rule>(r#"{"name": "a"}"#).is_ok());
/// assert!(serde_json::from_str::<Rule>(r#"{"name": "a", "x": 1}"#).is_err());
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, TypeGenerator)]
pub struct NoStrays;

/// A serde visitor that reads an empty map and fails on the first key.
struct StrayVisitor;

impl<'de> Visitor<'de> for StrayVisitor {
    type Value = NoStrays;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("no other keys")
    }

    fn visit_map<A: MapAccess<'de>>(
        self,
        mut map: A,
    ) -> Result<NoStrays, A::Error> {
        map.next_key::<String>()?.map_or(Ok(NoStrays), |key| {
            Err(de::Error::custom(format!("unknown field `{key}`")))
        })
    }
}

impl<'de> Deserialize<'de> for NoStrays {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        de.deserialize_map(StrayVisitor)
    }
}

#[cfg(test)]
mod no_strays_tests;

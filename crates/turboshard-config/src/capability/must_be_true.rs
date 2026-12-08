//! The `MustBeTrue` type for flag keys such as `host`, which are `true` or left
//! out.

use std::borrow::Cow;

use bolero_generator::TypeGenerator;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// # Required True Flag
///
/// A flag whose only valid value is `true`. The file expresses `false` by
/// leaving the key out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub struct MustBeTrue;

impl<'de> Deserialize<'de> for MustBeTrue {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        bool::deserialize(de)?.then_some(Self).ok_or_else(|| {
            de::Error::custom(
                "only `true` is allowed; leave the key out instead",
            )
        })
    }
}

impl Serialize for MustBeTrue {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_bool(true)
    }
}

impl JsonSchema for MustBeTrue {
    fn schema_name() -> Cow<'static, str> {
        "MustBeTrue".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": "boolean", "const": true })
    }
}

#[cfg(test)]
mod must_be_true_tests;

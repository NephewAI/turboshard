//! The value of a flag key such as `host`: `true`, or the key left out.

use std::borrow::Cow;

use bolero_generator::TypeGenerator;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A `true` that is written out; `false` is the key left out.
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
mod tests;

//! The `ScalarText` type, which reads a string, number or boolean from the file
//! as text.

use std::borrow::Cow;

use bolero_generator::{TypeGenerator, produce};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

mod visitor;

use visitor::ScalarVisitor;

/// # Step Scalar Text
///
/// A value that a step passes on as text. The file may write it as a string, a
/// number or a boolean.
#[derive(
    Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, TypeGenerator,
)]
pub struct ScalarText(
    #[generator(produce::<String>().with().chars('a'..='c').len(0usize..=3))]
    pub String,
);

impl<'de> Deserialize<'de> for ScalarText {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        de.deserialize_any(ScalarVisitor)
    }
}

impl Serialize for ScalarText {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_str(&self.0)
    }
}

impl JsonSchema for ScalarText {
    fn schema_name() -> Cow<'static, str> {
        "Scalar".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "anyOf": [
                {"type": "string"},
                {"type": "number"},
                {"type": "boolean"}
            ]
        })
    }
}

#[cfg(test)]
mod scalar_tests;

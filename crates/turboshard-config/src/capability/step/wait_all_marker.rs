//! The value of the `wait-all` key, which the runner reads as no value or as a
//! boolean.

use std::borrow::Cow;

use bolero_generator::TypeGenerator;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// # Wait For All Marker
///
/// The value of `wait-all`, which the runner takes as no value or as a
/// boolean. Either way the step waits for every background step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub struct WaitAllMarker;

impl<'de> Deserialize<'de> for WaitAllMarker {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        Option::<bool>::deserialize(de).map(|_| Self)
    }
}

impl Serialize for WaitAllMarker {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_bool(true)
    }
}

impl JsonSchema for WaitAllMarker {
    fn schema_name() -> Cow<'static, str> {
        "WaitAllMarker".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": ["boolean", "null"] })
    }
}

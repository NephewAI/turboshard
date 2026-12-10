//! The value of the `wait` key, which is one step id or a list of them.

use std::borrow::Cow;

use bolero_generator::{TypeGenerator, produce};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_with::de::DeserializeAs;
use serde_with::{OneOrMany, Same};
use turboshard_plan::StepId;

/// # Waited Step Ids
///
/// The ids of the background steps that a `wait` step waits for. The file
/// writes one id or a list of ids.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct WaitedIds(
    #[generator(produce::<Vec<_>>().with().len(1usize..=2))] pub Vec<StepId>,
);

impl<'de> Deserialize<'de> for WaitedIds {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        OneOrMany::<Same>::deserialize_as(de).map(Self)
    }
}

impl Serialize for WaitedIds {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(out)
    }
}

impl JsonSchema for WaitedIds {
    fn schema_name() -> Cow<'static, str> {
        "WaitedIds".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let id = generator.subschema_for::<StepId>();
        json_schema!({
            "anyOf": [id, { "type": "array", "items": id }]
        })
    }
}

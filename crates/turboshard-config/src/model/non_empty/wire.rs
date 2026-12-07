//! The serde and JSON Schema implementations that read and describe a non-empty
//! collection.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::{self, Deserialize, Deserializer};

use super::{FillableCollection, NonEmpty};

impl<'de, C: FillableCollection + Deserialize<'de>> Deserialize<'de>
    for NonEmpty<C>
{
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let items = C::deserialize(de)?;
        if items.is_empty() {
            return Err(de::Error::custom("must have at least one entry"));
        }
        Ok(Self(items))
    }
}

impl<C: FillableCollection + JsonSchema> JsonSchema for NonEmpty<C> {
    fn schema_name() -> Cow<'static, str> {
        C::schema_name()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let mut schema = C::json_schema(generator);
        C::require_entry(&mut schema);
        schema
    }
}

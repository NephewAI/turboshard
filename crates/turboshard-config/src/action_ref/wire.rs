//! An action ref on the wire: a string, with its JSON Schema.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::ActionRef;

impl Serialize for ActionRef {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ActionRef {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let text = String::deserialize(de)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

impl JsonSchema for ActionRef {
    fn schema_name() -> Cow<'static, str> {
        "ActionRef".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "description": "`$/path` in the repository, or \
                `owner/repo[/path]@<40-digit commit sha>`",
            "pattern": concat!(
                "^(\\$/[^@\\s]+|",
                "[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[^@\\s]+)?@[0-9a-fA-F]{40})$"
            )
        })
    }
}

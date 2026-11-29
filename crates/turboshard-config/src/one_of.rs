//! The `oneOf` schemas of values written in one of several ways.

use schemars::{Schema, json_schema};
use serde_json::{Value, json};

/// One way to write a value: an object with `key` and only `properties`.
pub(super) fn build_way(key: &str, properties: &Value) -> Value {
    json!({
        "type": "object",
        "properties": properties,
        "required": [key],
        "additionalProperties": false
    })
}

/// A value written in exactly one of the ways.
pub(super) fn one_of(description: &str, ways: &[Value]) -> Schema {
    json_schema!({ "description": description, "oneOf": ways })
}

//! A step's JSON Schema.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde_json::{Map, Value};

use super::{RawStep, Step};

/// The keys that belong to one way of writing a step.
const WAY_KEYS: [&str; 4] = ["uses", "with", "run", "shell"];

impl JsonSchema for Step {
    fn schema_name() -> Cow<'static, str> {
        "Step".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let raw = RawStep::json_schema(generator);
        let props = raw.get("properties").and_then(Value::as_object);
        let props = props.cloned().unwrap_or_default();
        json_schema!({
            "description": "exactly one of `uses` and `run`",
            "oneOf": [way(&props, "uses", "with"), way(&props, "run", "shell")]
        })
    }
}

/// A way to write a step: the shared keys, its own key and that key's partner.
fn way(props: &Map<String, Value>, key: &str, partner: &str) -> Schema {
    let kept: Map<String, Value> = props
        .iter()
        .filter(|(name, _)| {
            !WAY_KEYS.contains(&name.as_str())
                || name.as_str() == key
                || name.as_str() == partner
        })
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    json_schema!({
        "type": "object",
        "properties": kept,
        "required": [key],
        "additionalProperties": false
    })
}

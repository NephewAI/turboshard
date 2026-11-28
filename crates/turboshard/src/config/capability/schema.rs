//! A capability's JSON Schema.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use turboshard_plan::{CapName, DurationSeconds};

use super::{Capability, Setup};
use crate::config::step::Step;

impl JsonSchema for Capability {
    fn schema_name() -> Cow<'static, str> {
        "Capability".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let shared = SetupKeys::of(generator);
        let setup = generator.subschema_for::<Setup>();
        let steps = generator.subschema_for::<Step>();
        json_schema!({
            "description": "exactly one of `host: true`, `setup` and `steps`",
            "oneOf": [
                {
                    "type": "object",
                    "properties": { "host": { "const": true } },
                    "required": ["host"],
                    "additionalProperties": false
                },
                shared.way("setup", &setup),
                shared.way("steps", &json_schema!({
                    "type": "array", "items": steps, "minItems": 1
                })),
            ]
        })
    }
}

/// The keys a setup and steps capability share, as schemas.
struct SetupKeys {
    /// Setups to start after.
    after: Schema,
    /// Planned setup time.
    seconds: Schema,
}

impl SetupKeys {
    /// The shared keys' schemas.
    fn of(generator: &mut SchemaGenerator) -> Self {
        Self {
            after: generator.subschema_for::<Vec<CapName>>(),
            seconds: generator.subschema_for::<DurationSeconds>(),
        }
    }

    /// A way to write a capability: its own key and the shared keys.
    fn way(&self, key: &str, value: &Schema) -> Schema {
        json_schema!({
            "type": "object",
            "properties": {
                key: value,
                "host": { "const": false },
                "after": self.after,
                "setup-seconds": self.seconds
            },
            "required": [key],
            "additionalProperties": false
        })
    }
}

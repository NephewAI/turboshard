//! A capability's JSON Schema.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde_json::json;
use turboshard_plan::{CapName, DurationSeconds};

use super::{CapabilitySetup, ResolvedCapability};
use crate::one_of::{build_way, one_of};
use crate::step::SetupStep;

impl JsonSchema for ResolvedCapability {
    fn schema_name() -> Cow<'static, str> {
        "Capability".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let after = generator.subschema_for::<Vec<CapName>>();
        let seconds = generator.subschema_for::<DurationSeconds>();
        let setup = generator.subschema_for::<CapabilitySetup>();
        let steps = generator.subschema_for::<SetupStep>();
        let setup_way = |key: &str, value: serde_json::Value| {
            let properties = json!({
                key: value,
                "host": { "const": false },
                "after": after,
                "setup-seconds": seconds
            });
            build_way(key, &properties)
        };
        one_of(
            "exactly one of `host: true`, `setup` and `steps`",
            &[
                build_way("host", &json!({ "host": { "const": true } })),
                setup_way("setup", json!(setup)),
                setup_way(
                    "steps",
                    json!({ "type": "array", "items": steps, "minItems": 1 }),
                ),
            ],
        )
    }
}

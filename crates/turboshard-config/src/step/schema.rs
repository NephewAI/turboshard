//! A step's JSON Schema.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde_json::{Map, Value};

use super::{RawStep, SetupStep};
use crate::one_of::{build_way, one_of};

/// The keys that belong to one way of writing a step.
const WAY_KEYS: [&str; 4] = ["uses", "with", "run", "shell"];

impl JsonSchema for SetupStep {
    fn schema_name() -> Cow<'static, str> {
        "Step".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let raw = RawStep::json_schema(generator);
        let props = raw.get("properties").and_then(Value::as_object);
        let props = props.cloned().unwrap_or_default();
        let step_way = |key: &str, partner: &str| {
            let kept: Map<String, Value> = props
                .iter()
                .filter(|(name, _)| {
                    !WAY_KEYS.contains(&name.as_str())
                        || [key, partner].contains(&name.as_str())
                })
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect();
            build_way(key, &Value::Object(kept))
        };
        one_of(
            "exactly one of `uses` and `run`",
            &[step_way("uses", "with"), step_way("run", "shell")],
        )
    }
}

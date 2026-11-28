//! A capacity's JSON Schema.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde_json::{Value, json};
use turboshard_plan::{EnvVar, Label, RunnerReserve};

use super::Capacity;
use crate::config::text::RunnerGroup;

impl JsonSchema for Capacity {
    fn schema_name() -> Cow<'static, str> {
        "Capacity".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let shared = Shared::of(generator);
        let group = generator.subschema_for::<RunnerGroup>();
        json_schema!({
            "description": "exactly one of `runner-group` and `repo-runners`",
            "oneOf": [
                shared.probe("runner-group", &group, Some("repo-runners")),
                shared.probe(
                    "repo-runners",
                    &json_schema!({ "const": true }),
                    None,
                ),
            ]
        })
    }
}

/// The keys every capacity may have, as schemas.
struct Shared {
    /// Labels a runner must carry.
    labels: Schema,
    /// The probe token's variable.
    token: Schema,
    /// Free runners to leave.
    reserve: Schema,
}

impl Shared {
    /// The shared keys' schemas.
    fn of(generator: &mut SchemaGenerator) -> Self {
        Self {
            labels: generator.subschema_for::<Vec<Label>>(),
            token: generator.subschema_for::<EnvVar>(),
            reserve: generator.subschema_for::<RunnerReserve>(),
        }
    }

    /// A capacity form: the probe key, shared keys, and `off` set to false.
    fn probe(&self, key: &str, value: &Schema, off: Option<&str>) -> Schema {
        let mut schema = json_schema!({
            "type": "object",
            "properties": {
                key: value,
                "labels": self.labels,
                "token-env": self.token,
                "reserve": self.reserve
            },
            "required": [key],
            "additionalProperties": false
        });
        let props = schema.get_mut("properties").and_then(Value::as_object_mut);
        if let (Some(props), Some(off)) = (props, off) {
            props.insert(off.to_owned(), json!({ "const": false }));
        }
        schema
    }
}

//! A capacity's JSON Schema.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde_json::json;
use turboshard_plan::{EnvVar, Label, RunnerReserve};

use super::Capacity;
use crate::config::one_of::{one_of, way};
use crate::config::text::RunnerGroup;

impl JsonSchema for Capacity {
    fn schema_name() -> Cow<'static, str> {
        "Capacity".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let labels = generator.subschema_for::<Vec<Label>>();
        let token = generator.subschema_for::<EnvVar>();
        let reserve = generator.subschema_for::<RunnerReserve>();
        let group = generator.subschema_for::<RunnerGroup>();
        let probe_way = |key: &str, value: serde_json::Value, off: &str| {
            let properties = json!({
                key: value,
                off: { "const": false },
                "labels": labels,
                "token-env": token,
                "reserve": reserve
            });
            way(key, &properties)
        };
        one_of(
            "exactly one of `runner-group` and `repo-runners`",
            &[
                probe_way("runner-group", json!(group), "repo-runners"),
                way(
                    "repo-runners",
                    &json!({
                        "repo-runners": { "const": true },
                        "labels": labels,
                        "token-env": token,
                        "reserve": reserve
                    }),
                ),
            ],
        )
    }
}

//! The JSON Schema of an action reference, which the file writes as a string.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};

use super::ActionRef;

impl JsonSchema for ActionRef {
    fn schema_name() -> Cow<'static, str> {
        "ActionRef".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "description": "`./path` in the workspace (`$/path` reads the \
                same), or `owner/repo[/path]@<40-digit commit sha>`",
            "pattern": concat!(
                "^((\\./|\\$/)[^@\\s]*|",
                "[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[^@\\s]+)?@[0-9a-fA-F]{40})$"
            )
        })
    }
}

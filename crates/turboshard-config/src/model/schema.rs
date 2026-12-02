//! The schema as Pkl wants it: short descriptions, optional without null.

use schemars::Schema;
use schemars::transform::Transform;
use serde_json::{Value, json};

/// Cuts each description to a paragraph and each `Option` to its value.
#[derive(Clone)]
pub(super) struct PklSchemaShape;

impl PklSchemaShape {
    /// Cuts a schema's description to its first paragraph.
    fn keep_first_paragraph(schema: &mut Schema) {
        let first = schema
            .get("description")
            .and_then(Value::as_str)
            .and_then(|text| text.split("\n\n").next())
            .map(str::to_owned);
        if let Some(text) = first {
            schema.insert("description".to_owned(), text.into());
        }
    }

    /// Drops `null` from an optional value's schema, which Pkl writes as `T?`.
    fn drop_null_alternative(schema: &mut Schema) {
        let null = json!({ "type": "null" });
        let other = schema
            .get("anyOf")
            .and_then(Value::as_array)
            .filter(|any| any.contains(&null))
            .and_then(|any| any.iter().find(|one| **one != null))
            .and_then(Value::as_object)
            .cloned();
        if let Some(keys) = other {
            schema.remove("anyOf");
            keys.into_iter().for_each(|(key, value)| {
                schema.insert(key, value);
            });
        }
        let kind = schema
            .get("type")
            .and_then(Value::as_array)
            .filter(|kinds| kinds.contains(&json!("null")))
            .and_then(|kinds| kinds.iter().find(|one| **one != json!("null")))
            .cloned();
        if let Some(only) = kind {
            schema.insert("type".to_owned(), only);
        }
    }
}

impl Transform for PklSchemaShape {
    fn transform(&mut self, schema: &mut Schema) {
        Self::keep_first_paragraph(schema);
        Self::drop_null_alternative(schema);
    }
}

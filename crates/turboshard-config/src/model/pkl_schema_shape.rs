//! The schema as Pkl wants it: short descriptions, optional without null.

use schemars::Schema;
use schemars::transform::Transform;
use serde_json::{Map, Value, json};

/// Cuts each description to a paragraph, each `Option` to its value, and
/// each choice of objects to one object of optional keys.
#[derive(Clone)]
pub(super) struct PklSchemaShape;

impl Transform for PklSchemaShape {
    fn transform(&mut self, schema: &mut Schema) {
        keep_first_paragraph(schema);
        drop_null_alternative(schema);
        merge_object_alternatives(schema);
    }
}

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

/// The properties of an alternative that is an object with some; the
/// alternative's description goes to a lone property that has none.
fn find_object_properties(alternative: &Value) -> Option<Map<String, Value>> {
    let properties =
        alternative
            .get("properties")
            .and_then(Value::as_object)
            .filter(|_| alternative.get("type") == Some(&json!("object")))?;
    let note = alternative
        .get("description")
        .filter(|_| properties.len() == 1);
    Some(
        properties
            .iter()
            .map(|(key, value)| {
                let mut value = value.clone();
                if let (Some(note), Some(object)) =
                    (note, value.as_object_mut())
                {
                    object.entry("description").or_insert_with(|| note.clone());
                }
                (key.clone(), value)
            })
            .collect(),
    )
}

/// Turns a choice of objects into one object whose keys are all optional,
/// which Pkl writes as a class; loading checks that one was chosen.
fn merge_object_alternatives(schema: &mut Schema) {
    let alternatives = ["oneOf", "anyOf"].into_iter().find_map(|keyword| {
        let all = schema.get(keyword)?.as_array()?.clone();
        let objects =
            all.iter().all(|one| find_object_properties(one).is_some());
        (objects && !all.is_empty()).then_some((keyword, all))
    });
    if let Some((keyword, all)) = alternatives {
        let own = schema
            .get("properties")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let merged: Map<String, Value> = all
            .iter()
            .filter_map(find_object_properties)
            .flatten()
            .fold(own, |mut kept, (key, value)| {
                kept.entry(key).or_insert(value);
                kept
            });
        schema.remove(keyword);
        schema.insert("type".to_owned(), "object".into());
        schema.insert("properties".to_owned(), merged.into());
    }
}

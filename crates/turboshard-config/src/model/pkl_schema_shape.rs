//! The schema transform that reshapes the JSON Schema for Pkl: short
//! descriptions and optional values without `null`.

use schemars::Schema;
use schemars::transform::Transform;
use serde_json::{Map, Value, json};

/// Applies the three Pkl-specific schema adjustments to every schema node.
#[derive(Clone)]
pub(super) struct PklSchemaShape;

impl Transform for PklSchemaShape {
    fn transform(&mut self, schema: &mut Schema) {
        keep_first_paragraph(schema);
        drop_null_alternative(schema);
        merge_object_alternatives(schema);
    }
}

/// Cuts a schema's description down to its first paragraph.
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

/// Drops `null` from an optional value's schema, because Pkl writes such a
/// value as `T?`.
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

/// Returns the properties of the object alternatives nested in an alternative.
fn find_nested_properties(
    alternative: &Value,
) -> impl Iterator<Item = (String, Value)> + '_ {
    ["oneOf", "anyOf"]
        .into_iter()
        .filter_map(|keyword| alternative.get(keyword)?.as_array())
        .flatten()
        .filter_map(find_object_properties)
        .flatten()
}

/// Returns the properties of an object alternative, including those of the
/// alternatives nested in it; a lone property takes the alternative's
/// description.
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
                    object.insert("description".to_owned(), note.clone());
                }
                (key.clone(), value)
            })
            .chain(find_nested_properties(alternative))
            .fold(Map::new(), |mut kept, (key, value)| {
                kept.entry(key).or_insert(value);
                kept
            }),
    )
}

/// Merges a choice between objects into one object whose keys are all optional.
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

#[cfg(test)]
mod pkl_schema_shape_tests;

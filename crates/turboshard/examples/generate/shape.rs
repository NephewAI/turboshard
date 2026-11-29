//! The keys of an object schema.

use serde_json::Value;

use super::pkl::PklRenderer;
use super::schema::SchemaKind;

/// A key every variant of an object has.
pub(super) struct BaseKey {
    /// The key as written in the config.
    pub(super) key: String,
    /// Its schema.
    pub(super) value: Value,
    /// Whether it must be set.
    pub(super) needed: bool,
}

/// An object schema's keys, split by who needs them.
pub(super) struct SchemaShape {
    /// Keys every variant has, with whether they are required.
    pub(super) base: Vec<BaseKey>,
    /// Each variant's keys, and the ones it requires.
    pub(super) variants: Vec<ShapeVariant>,
}

/// One of the ways an object may be written.
pub(super) struct ShapeVariant {
    /// Its keys, with their schemas.
    pub(super) keys: Vec<(String, Value)>,
    /// The keys it must have.
    pub(super) required: Vec<String>,
}

impl SchemaShape {
    /// The keys of an object, and of each way it can be written.
    pub(super) fn from_schema(schema: &Value) -> Self {
        let required = Self::read_required_keys(schema);
        let base = Self::read_property_keys(schema)
            .into_iter()
            .map(|(key, value)| {
                let needed = required.contains(&key);
                BaseKey { key, value, needed }
            })
            .collect();
        let variants = Self::variants_of(schema)
            .map(|all| {
                all.iter()
                    .map(|one| ShapeVariant {
                        keys: Self::read_property_keys(one),
                        required: Self::read_required_keys(one),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self { base, variants }
    }

    /// Whether a schema is an object with keys of its own.
    pub(super) fn is_object(schema: &Value) -> bool {
        schema.get("properties").is_some()
            || Self::variants_of(schema).is_some_and(|all| {
                all.iter().all(|v| v.get("properties").is_some())
            })
    }

    /// The `oneOf` variants of a schema that are objects.
    fn variants_of(schema: &Value) -> Option<&Vec<Value>> {
        schema.get("oneOf")?.as_array().filter(|all| {
            all.iter().all(|one| {
                SchemaKind::from_schema(one) == Some(SchemaKind::Object)
            })
        })
    }

    /// The `required` keys of an object schema.
    pub(super) fn read_required_keys(schema: &Value) -> Vec<String> {
        let list = schema.get("required").and_then(Value::as_array);
        list.into_iter()
            .flatten()
            .filter_map(|key| key.as_str().map(str::to_owned))
            .collect()
    }

    /// The `properties` of an object schema, in order.
    pub(super) fn read_property_keys(schema: &Value) -> Vec<(String, Value)> {
        let props = schema.get("properties").and_then(Value::as_object);
        props
            .into_iter()
            .flatten()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect()
    }
}

impl ShapeVariant {
    /// The keys a variant needs: required ones set, constant ones pinned.
    pub(super) fn build_constraints(&self) -> Vec<String> {
        let keys = self.keys.iter();
        keys.filter_map(|(key, value)| {
            let member = format!("this.{}", PklRenderer::quote_member(key));
            let required = self.required.contains(key);
            match (required, value.get("const")) {
                (true, None) => Some(format!("{member} != null")),
                (true, Some(only)) => Some(format!("{member} == {only}")),
                (false, Some(only)) => {
                    Some(format!("({member} == null || {member} == {only})"))
                }
                (false, None) => None,
            }
        })
        .collect()
    }
}

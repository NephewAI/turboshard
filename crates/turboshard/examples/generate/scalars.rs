//! Scalars, lists and maps as Pkl types.

use serde_json::Value;

use super::pkl::PklRenderer;
use super::schema::IntegerFormat;

impl PklRenderer<'_> {
    /// A constant as a Pkl type.
    pub(super) fn render_literal(value: &Value) -> String {
        match value {
            Value::String(text) => format!("{text:?}"),
            Value::Bool(flag) => format!("Boolean(this == {flag})"),
            other => format!("Number(this == {other})"),
        }
    }

    /// A string, with its pattern.
    pub(super) fn render_string(schema: &Value) -> String {
        match schema.get("pattern").and_then(Value::as_str) {
            Some(pattern) => format!("String(matches(Regex(#\"{pattern}\"#)))"),
            None => String::from("String"),
        }
    }

    /// A whole number, with its bounds.
    pub(super) fn render_integer(schema: &Value) -> String {
        let (full_low, full_high, alias) =
            IntegerFormat::from_schema(schema).to_range();
        let low = schema
            .get("minimum")
            .and_then(Value::as_i64)
            .unwrap_or(full_low);
        let high = schema
            .get("maximum")
            .and_then(Value::as_i64)
            .unwrap_or(full_high);
        if (low, high) == (full_low, full_high) {
            return alias.to_owned();
        }
        match (
            schema.get("minimum").is_some(),
            schema.get("maximum").is_some(),
        ) {
            (_, true) => format!("Int(isBetween({low}, {high}))"),
            _ => format!("Int(this >= {low})"),
        }
    }

    /// A number, above zero when the schema says so.
    pub(super) fn render_number(schema: &Value) -> String {
        match schema.get("exclusiveMinimum").and_then(Value::as_f64) {
            Some(low) => format!("Number(this > {low})"),
            None => String::from("Number"),
        }
    }

    /// A list, not empty when the schema says so.
    pub(super) fn render_array(
        &mut self,
        owner: &str,
        schema: &Value,
    ) -> String {
        let item = schema.get("items").map_or_else(
            || String::from("Any"),
            |one| self.render_type(owner, one),
        );
        let item = if item.contains('|') {
            format!("({item})")
        } else {
            item
        };
        match schema.get("minItems").and_then(Value::as_u64) {
            Some(least) if least > 0 => format!("Listing<{item}>(!isEmpty)"),
            _ => format!("Listing<{item}>"),
        }
    }

    /// A map from names to values, not empty when the schema says so.
    pub(super) fn render_mapping(
        &mut self,
        owner: &str,
        schema: &Value,
    ) -> String {
        let value = schema
            .get("additionalProperties")
            .filter(|one| one.is_object())
            .map_or_else(
                || String::from("Any"),
                |one| self.render_type(owner, one),
            );
        match schema.get("minProperties").and_then(Value::as_u64) {
            Some(least) if least > 0 => {
                format!("Mapping<String, {value}>(!isEmpty)")
            }
            _ => format!("Mapping<String, {value}>"),
        }
    }
}

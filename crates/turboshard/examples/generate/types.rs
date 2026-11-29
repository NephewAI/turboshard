//! Schemas as Pkl types.

use serde_json::Value;

use super::pkl::PklRenderer;
use super::schema::SchemaKind;
use super::shape::SchemaShape;

impl PklRenderer<'_> {
    /// The schema a `$ref` points at, or the schema itself.
    pub(super) fn resolve_schema<'s>(&'s self, schema: &'s Value) -> &'s Value {
        Self::find_reference_name(schema)
            .and_then(|name| self.defs.get(name))
            .unwrap_or(schema)
    }

    /// The one value a number may have, when its bounds meet.
    pub(super) fn find_fixed_value(&self, schema: &Value) -> Option<String> {
        let schema = self.resolve_schema(schema);
        let low = schema.get("minimum")?;
        (schema.get("maximum") == Some(low)).then(|| low.to_string())
    }

    /// A schema as a Pkl type; inline objects become classes named for `owner`.
    pub(super) fn render_type(
        &mut self,
        owner: &str,
        schema: &Value,
    ) -> String {
        if let Some(name) = Self::find_reference_name(schema) {
            return name.to_owned();
        }
        if let Some(all) = schema.get("allOf").and_then(Value::as_array) {
            return all.first().map_or_else(
                || String::from("Any"),
                |one| self.render_type(owner, one),
            );
        }
        if let Some(options) = Self::find_options(schema) {
            return self.render_union(owner, options);
        }
        self.render_plain_type(owner, schema)
    }

    /// The `anyOf` or `oneOf` of a schema with no shared keys of its own.
    fn find_options(schema: &Value) -> Option<&Vec<Value>> {
        if schema.get("properties").is_some() {
            return None;
        }
        schema
            .get("anyOf")
            .or_else(|| schema.get("oneOf"))?
            .as_array()
    }

    /// Several types as one: a union, or an optional type when one is null.
    fn render_union(&mut self, owner: &str, options: &[Value]) -> String {
        let nullable = options
            .iter()
            .any(|one| SchemaKind::from_schema(one) == Some(SchemaKind::Null));
        let mut types: Vec<String> = Vec::new();
        for (index, one) in options.iter().enumerate() {
            if SchemaKind::from_schema(one) == Some(SchemaKind::Null) {
                continue;
            }
            types.push(self.member_type(owner, index, one));
        }
        let joined = types.join("|");
        match (nullable, types.len()) {
            (true, 1) => format!("{joined}?"),
            (true, _) => format!("({joined})?"),
            (false, _) => joined,
        }
    }

    /// One member of a union; an inline object becomes a class of its own.
    fn member_type(
        &mut self,
        owner: &str,
        index: usize,
        schema: &Value,
    ) -> String {
        if schema.get("properties").is_none() {
            return self.render_type(owner, schema);
        }
        let first = SchemaShape::read_required_keys(schema)
            .first()
            .cloned()
            .or_else(|| {
                SchemaShape::read_property_keys(schema)
                    .first()
                    .map(|(key, _)| key.clone())
            });
        let suffix = first.map_or_else(
            || index.to_string(),
            |key| Self::to_pascal_case(&key),
        );
        let name = format!("{owner}{suffix}");
        self.write_object(&name, schema);
        name
    }

    /// A schema with a `type`, as a Pkl type with its constraints.
    fn render_plain_type(&mut self, owner: &str, schema: &Value) -> String {
        if let Some(value) = schema.get("const") {
            return Self::render_literal(value);
        }
        match SchemaKind::from_schema(schema) {
            Some(SchemaKind::String) => Self::render_string(schema),
            Some(SchemaKind::Integer) => Self::render_integer(schema),
            Some(SchemaKind::Number) => Self::render_number(schema),
            Some(SchemaKind::Boolean) => String::from("Boolean"),
            Some(SchemaKind::Array) => self.render_array(owner, schema),
            Some(SchemaKind::Object) => self.render_mapping(owner, schema),
            Some(SchemaKind::Null) | None => String::from("Any"),
        }
    }
}

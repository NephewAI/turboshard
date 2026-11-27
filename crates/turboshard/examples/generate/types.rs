//! Schemas as Pkl types.

use serde_json::Value;

use super::pkl::Pkl;
use super::schema::Kind;
use super::shape::Shape;

impl Pkl<'_> {
    /// The schema a `$ref` points at, or the schema itself.
    pub(super) fn resolved<'s>(&'s self, schema: &'s Value) -> &'s Value {
        Self::reference(schema)
            .and_then(|name| self.defs.get(name))
            .unwrap_or(schema)
    }

    /// The one value a number may have, when its bounds meet.
    pub(super) fn fixed(&self, schema: &Value) -> Option<String> {
        let schema = self.resolved(schema);
        let low = schema.get("minimum")?;
        (schema.get("maximum") == Some(low)).then(|| low.to_string())
    }

    /// A schema as a Pkl type; inline objects become classes named for `owner`.
    pub(super) fn ty(&mut self, owner: &str, schema: &Value) -> String {
        if let Some(name) = Self::reference(schema) {
            return name.to_owned();
        }
        if let Some(all) = schema.get("allOf").and_then(Value::as_array) {
            return all.first().map_or_else(
                || String::from("Any"),
                |one| self.ty(owner, one),
            );
        }
        if let Some(options) = Self::options(schema) {
            return self.union(owner, options);
        }
        self.plain(owner, schema)
    }

    /// The `anyOf` or `oneOf` of a schema with no shared keys of its own.
    fn options(schema: &Value) -> Option<&Vec<Value>> {
        if schema.get("properties").is_some() {
            return None;
        }
        schema
            .get("anyOf")
            .or_else(|| schema.get("oneOf"))?
            .as_array()
    }

    /// Several types as one: a union, or an optional type when one is null.
    fn union(&mut self, owner: &str, options: &[Value]) -> String {
        let nullable =
            options.iter().any(|one| Kind::of(one) == Some(Kind::Null));
        let mut types: Vec<String> = Vec::new();
        for (index, one) in options.iter().enumerate() {
            if Kind::of(one) == Some(Kind::Null) {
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
            return self.ty(owner, schema);
        }
        let first = Shape::required(schema).first().cloned().or_else(|| {
            Shape::keys(schema).first().map(|(key, _)| key.clone())
        });
        let suffix =
            first.map_or_else(|| index.to_string(), |key| Self::pascal(&key));
        let name = format!("{owner}{suffix}");
        self.object(&name, schema);
        name
    }

    /// A schema with a `type`, as a Pkl type with its constraints.
    fn plain(&mut self, owner: &str, schema: &Value) -> String {
        if let Some(value) = schema.get("const") {
            return Self::literal(value);
        }
        match Kind::of(schema) {
            Some(Kind::String) => Self::string(schema),
            Some(Kind::Integer) => Self::integer(schema),
            Some(Kind::Number) => Self::number(schema),
            Some(Kind::Boolean) => String::from("Boolean"),
            Some(Kind::Array) => self.array(owner, schema),
            Some(Kind::Object) => self.mapping(owner, schema),
            Some(Kind::Null) | None => String::from("Any"),
        }
    }
}

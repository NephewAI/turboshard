//! Names in the Pkl module.

use serde_json::Value;

use super::pkl::Pkl;

/// Pkl words that can't name a property unquoted.
const KEYWORDS: [&str; 14] = [
    "if",
    "when",
    "for",
    "in",
    "is",
    "as",
    "class",
    "function",
    "new",
    "module",
    "null",
    "this",
    "import",
    "typealias",
];

impl Pkl<'_> {
    /// A property name, quoted when Pkl needs it.
    pub(super) fn member(key: &str) -> String {
        let plain = key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !KEYWORDS.contains(&key)
            && !key.starts_with(|c: char| c.is_ascii_digit());
        if plain {
            key.to_owned()
        } else {
            format!("`{key}`")
        }
    }

    /// A name in `PascalCase`.
    pub(super) fn pascal(text: &str) -> String {
        text.split(['-', '_'])
            .map(|word| {
                let mut chars = word.chars();
                chars.next().map_or_else(String::new, |first| {
                    first.to_uppercase().chain(chars).collect()
                })
            })
            .collect()
    }

    /// The name a `$ref` points at.
    pub(super) fn reference(schema: &Value) -> Option<&str> {
        schema.get("$ref")?.as_str()?.rsplit('/').next()
    }
}

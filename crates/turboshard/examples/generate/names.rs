//! Names in the Pkl module.

use serde_json::Value;

use super::pkl::PklRenderer;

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

impl PklRenderer<'_> {
    /// A property name, quoted when Pkl needs it.
    pub(super) fn quote_member(key: &str) -> String {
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
    pub(super) fn to_pascal_case(text: &str) -> String {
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
    pub(super) fn find_reference_name(schema: &Value) -> Option<&str> {
        schema.get("$ref")?.as_str()?.rsplit('/').next()
    }
}

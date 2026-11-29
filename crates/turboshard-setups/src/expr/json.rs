//! Building the JSON that contexts are made of.

use serde_json::Value;

/// An object from `(key, value)` pairs.
pub(crate) fn build_object<K: Into<String>>(
    members: impl IntoIterator<Item = (K, Value)>,
) -> Value {
    Value::Object(members.into_iter().map(|(k, v)| (k.into(), v)).collect())
}

/// Text from anything that prints.
pub(crate) fn show_text<T: ToString + ?Sized>(text: &T) -> Value {
    Value::String(text.to_string())
}

/// The text of a value that may be missing; null when it is.
pub(crate) fn show_or_null<T: ToString>(value: Option<&T>) -> Value {
    value.map_or(Value::Null, show_text)
}

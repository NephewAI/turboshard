//! Looking into JSON by a path of keys.

use serde_json::Value;

/// Reads JSON values.
pub(in crate::commands::plan::tests) struct Json;

impl Json {
    /// The value at a path of keys.
    pub(in crate::commands::plan::tests) fn at<'v>(
        value: &'v Value,
        path: &[&str],
    ) -> Option<&'v Value> {
        path.iter().try_fold(value, |value, key| value.get(*key))
    }

    /// The text at a path of keys.
    pub(in crate::commands::plan::tests) fn text<'v>(
        value: &'v Value,
        path: &[&str],
    ) -> Option<&'v str> {
        Self::at(value, path).and_then(Value::as_str)
    }
}

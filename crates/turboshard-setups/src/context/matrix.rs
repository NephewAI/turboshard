//! The shard's matrix entry.

use serde::Serialize;

use super::ContextError;

/// The shard's matrix entry, as the `matrix` context reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct MatrixContext(pub serde_json::Value);

impl MatrixContext {
    /// The matrix entry of anything serializable, such as a `MatrixContext`.
    pub fn from_entry<T: Serialize>(entry: &T) -> Result<Self, ContextError> {
        serde_json::to_value(entry).map(Self).map_err(|error| {
            ContextError::MatrixContext {
                reason: error.to_string(),
            }
        })
    }
}

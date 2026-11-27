//! The shard's matrix entry.

use serde::Serialize;

use super::ContextError;
use crate::environment::Reason;

/// The shard's matrix entry, as the `matrix` context reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct Matrix(pub serde_json::Value);

impl Matrix {
    /// The matrix entry of anything that serializes, such as the planner's `MatrixEntry`.
    pub fn of<T: Serialize>(entry: &T) -> Result<Self, ContextError> {
        serde_json::to_value(entry).map(Self).map_err(|error| {
            ContextError::Matrix {
                reason: Reason::from(error.to_string()),
            }
        })
    }
}

//! Shared by the environment properties.

use crate::environment::{EnvironmentError, InputError};

/// Why a property's setup went wrong.
#[derive(Debug, thiserror::Error)]
pub enum CaseError {
    /// The environment didn't build.
    #[error(transparent)]
    ProcessEnvironment(#[from] EnvironmentError),
    /// The inputs didn't parse.
    #[error(transparent)]
    Input(#[from] InputError),
    /// JSON failed.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

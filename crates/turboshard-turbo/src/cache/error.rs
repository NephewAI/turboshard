//! Why a value couldn't be stored or read.

/// Why a value couldn't be stored or read.
#[derive(Debug, thiserror::Error)]
pub enum CacheError {
    /// The remote cache could not be set up.
    #[error("couldn't set up the remote cache: {0}")]
    Setup(String),
    /// The cache refused or lost the value.
    #[error("the remote cache failed: {0}")]
    Cache(String),
    /// The staged file could not be written or read.
    #[error("couldn't stage the value: {0}")]
    Stage(String),
    /// The value is not the JSON this build writes.
    #[error("the stored value doesn't parse: {0}")]
    Value(String),
}

impl CacheError {
    /// A setup failure from `error`.
    pub(super) fn from_setup(error: &impl std::fmt::Display) -> Self {
        Self::Setup(error.to_string())
    }

    /// A cache failure from `error`.
    pub(super) fn from_cache(error: &impl std::fmt::Display) -> Self {
        Self::Cache(error.to_string())
    }

    /// A staging failure from `error`.
    pub(super) fn from_stage(error: &impl std::fmt::Display) -> Self {
        Self::Stage(error.to_string())
    }

    /// A value failure from `error`.
    pub(super) fn from_value(error: &impl std::fmt::Display) -> Self {
        Self::Value(error.to_string())
    }
}

impl From<std::io::Error> for CacheError {
    fn from(error: std::io::Error) -> Self {
        Self::from_stage(&error)
    }
}

impl From<turbopath::PathError> for CacheError {
    fn from(error: turbopath::PathError) -> Self {
        Self::from_stage(&error)
    }
}

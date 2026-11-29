//! Why a value couldn't be stored or read.

text_type!(
    /// What the cache or the disk said when a value wouldn't store or load.
    Cause
);

/// Why a value couldn't be stored or read.
#[derive(Debug, thiserror::Error)]
pub enum CacheError {
    /// The remote cache could not be set up.
    #[error("couldn't set up the remote cache: {0}")]
    Setup(Cause),
    /// The cache refused or lost the value.
    #[error("the remote cache failed: {0}")]
    Cache(Cause),
    /// The staged file could not be written or read.
    #[error("couldn't stage the value: {0}")]
    Stage(Cause),
    /// The value is not the JSON this build writes.
    #[error("the stored value doesn't parse: {0}")]
    Value(Cause),
}

impl CacheError {
    /// A setup failure from `error`.
    pub(super) fn setup(error: &impl std::fmt::Display) -> Self {
        Self::Setup(Cause::from(error.to_string()))
    }

    /// A cache failure from `error`.
    pub(super) fn cache(error: &impl std::fmt::Display) -> Self {
        Self::Cache(Cause::from(error.to_string()))
    }

    /// A staging failure from `error`.
    pub(super) fn stage(error: &impl std::fmt::Display) -> Self {
        Self::Stage(Cause::from(error.to_string()))
    }

    /// A value failure from `error`.
    pub(super) fn value(error: &impl std::fmt::Display) -> Self {
        Self::Value(Cause::from(error.to_string()))
    }
}

impl From<std::io::Error> for CacheError {
    fn from(error: std::io::Error) -> Self {
        Self::stage(&error)
    }
}

impl From<turbopath::PathError> for CacheError {
    fn from(error: turbopath::PathError) -> Self {
        Self::stage(&error)
    }
}

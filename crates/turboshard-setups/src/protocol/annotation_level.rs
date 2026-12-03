//! How serious an annotation is.

use actions_rs::AnnotationKind;
use bolero_generator::TypeGenerator;

/// How serious an annotation is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum AnnotationLevel {
    /// `::notice`.
    Notice,
    /// `::warning`.
    Warning,
    /// `::error`.
    Error,
}

impl From<AnnotationLevel> for AnnotationKind {
    /// The kind `actions-rs` writes for the level.
    fn from(level: AnnotationLevel) -> Self {
        match level {
            AnnotationLevel::Notice => Self::Notice,
            AnnotationLevel::Warning => Self::Warning,
            AnnotationLevel::Error => Self::Error,
        }
    }
}

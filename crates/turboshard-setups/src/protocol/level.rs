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

impl AnnotationLevel {
    /// The kind `actions-rs` writes for this level.
    pub(crate) const fn to_kind(self) -> AnnotationKind {
        match self {
            Self::Notice => AnnotationKind::Notice,
            Self::Warning => AnnotationKind::Warning,
            Self::Error => AnnotationKind::Error,
        }
    }
}

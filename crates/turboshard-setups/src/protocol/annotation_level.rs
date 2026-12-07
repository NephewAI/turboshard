//! This module holds the severity of an annotation.

use actions_rs::AnnotationKind;
use bolero_generator::TypeGenerator;

/// # Annotation Level
///
/// How serious an annotation is: a notice, a warning or an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum AnnotationLevel {
    /// The `::notice` command.
    Notice,
    /// The `::warning` command.
    Warning,
    /// The `::error` command.
    Error,
}

impl From<AnnotationLevel> for AnnotationKind {
    /// Converts the level into the kind that `actions-rs` writes.
    fn from(level: AnnotationLevel) -> Self {
        match level {
            AnnotationLevel::Notice => Self::Notice,
            AnnotationLevel::Warning => Self::Warning,
            AnnotationLevel::Error => Self::Error,
        }
    }
}

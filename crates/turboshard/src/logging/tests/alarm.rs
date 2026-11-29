//! Whether an annotation event is an error or a warning.

use bolero_generator::TypeGenerator;

use super::foreign::{ForeignError, ForeignWarn};
use super::raise::RaiseEvent;
use turboshard_setups::protocol::AnnotationLevel;

/// Whether an annotation event is an error or a warning.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub enum AlarmLevel {
    /// `error!`.
    Error,
    /// `warn!`.
    Warning,
}

impl AlarmLevel {
    /// Raises an event from a crate that isn't turboshard.
    pub fn raise_from_foreign_crate(self) {
        match self {
            Self::Error => ForeignError::raise_event("foreign"),
            Self::Warning => ForeignWarn::raise_event("foreign"),
        }
    }

    /// The level the annotation carries.
    pub const fn to_log_level(self) -> AnnotationLevel {
        match self {
            Self::Error => AnnotationLevel::Error,
            Self::Warning => AnnotationLevel::Warning,
        }
    }
}

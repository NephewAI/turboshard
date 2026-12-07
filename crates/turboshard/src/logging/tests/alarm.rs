//! Whether an annotation event is an error or a warning.

use bolero_generator::TypeGenerator;

use super::foreign::{ForeignError, ForeignWarn};
use super::raise::RaiseEvent;
use turboshard_setups::protocol::AnnotationLevel;

/// The two levels at which an annotation event can be raised, either an error
/// or a warning.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub enum AlarmLevel {
    /// An event raised with the `error!` macro.
    Error,
    /// An event raised with the `warn!` macro.
    Warning,
}

impl AlarmLevel {
    /// Raises an event from a crate that is not turboshard.
    pub fn raise_from_foreign_crate(self) {
        match self {
            Self::Error => ForeignError::raise_event("foreign"),
            Self::Warning => ForeignWarn::raise_event("foreign"),
        }
    }

    /// Returns the annotation level that this event level maps to.
    pub const fn to_log_level(self) -> AnnotationLevel {
        match self {
            Self::Error => AnnotationLevel::Error,
            Self::Warning => AnnotationLevel::Warning,
        }
    }
}

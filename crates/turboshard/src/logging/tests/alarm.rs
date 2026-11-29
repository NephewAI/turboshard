//! Whether an annotation event is an error or a warning.

use bolero_generator::TypeGenerator;

use super::foreign::{ForeignError, ForeignWarn};
use super::raise::Raise;
use turboshard_setups::protocol::AnnotationLevel;

/// Whether an annotation event is an error or a warning.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub enum Alarm {
    /// `error!`.
    Error,
    /// `warn!`.
    Warning,
}

impl Alarm {
    /// Raises an event from a crate that isn't turboshard.
    pub fn foreign(self) {
        match self {
            Self::Error => ForeignError::raise("foreign"),
            Self::Warning => ForeignWarn::raise("foreign"),
        }
    }

    /// The level the annotation carries.
    pub const fn level(self) -> AnnotationLevel {
        match self {
            Self::Error => AnnotationLevel::Error,
            Self::Warning => AnnotationLevel::Warning,
        }
    }
}

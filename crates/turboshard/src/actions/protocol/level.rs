//! How serious an annotation is.

use std::fmt::{self, Display};

use bolero_generator::TypeGenerator;

/// How serious an annotation is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Level {
    /// `::notice`.
    Notice,
    /// `::warning`.
    Warning,
    /// `::error`.
    Error,
}

impl Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Notice => "notice",
            Self::Warning => "warning",
            Self::Error => "error",
        })
    }
}

//! An output's name and description in `action.yml`.

use std::fmt::{self, Display};

/// An output's name in `action.yml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputName(&'static str);

/// An output's description in `action.yml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputDescription(&'static str);

impl OutputName {
    /// A name from its text.
    pub(super) const fn new(text: &'static str) -> Self {
        Self(text)
    }
}

impl OutputDescription {
    /// A description from its text.
    pub(super) const fn new(text: &'static str) -> Self {
        Self(text)
    }
}

impl Display for OutputName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl AsRef<str> for OutputName {
    fn as_ref(&self) -> &str {
        self.0
    }
}

impl Display for OutputDescription {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl AsRef<str> for OutputDescription {
    fn as_ref(&self) -> &str {
        self.0
    }
}

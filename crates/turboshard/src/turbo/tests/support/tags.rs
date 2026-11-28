use std::fs;
use std::path::Path;

use bolero_generator::TypeGenerator;

use super::failure::Failure;

/// The tags a package's turbo.json gives its tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Tags {
    /// No turbo.json in the package.
    Absent,
    /// A tag that asks for nothing.
    Plain,
    /// `needs:first`.
    First,
    /// `needs:second` and a plain tag.
    Second,
}

impl Tags {
    /// The package's turbo.json, when it has one.
    const fn json(self) -> Option<&'static str> {
        match self {
            Self::Absent => None,
            Self::Plain => Some(r#"{"extends":["//"],"tags":["plain"]}"#),
            Self::First => Some(r#"{"extends":["//"],"tags":["needs:first"]}"#),
            Self::Second => {
                Some(r#"{"extends":["//"],"tags":["needs:second","plain"]}"#)
            }
        }
    }
}

impl Tags {
    /// Writes the package's turbo.json in `directory`, when it has one.
    pub(super) fn write(self, directory: &Path) -> Result<(), Failure> {
        if let Some(json) = self.json() {
            fs::write(directory.join("turbo.json"), json)?;
        }
        Ok(())
    }
}

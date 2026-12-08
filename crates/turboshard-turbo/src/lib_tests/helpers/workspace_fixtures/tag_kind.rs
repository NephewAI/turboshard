//! The tags that a fixture package's `turbo.json` gives its tasks.

use std::fs;
use std::path::Path;

use bolero_generator::TypeGenerator;

use crate::lib_tests::helpers::test_failure::TestFailure;

/// The tags that a package's `turbo.json` gives its tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum TagKind {
    /// The package has no `turbo.json`.
    Absent,
    /// The package has a tag that asks for nothing.
    Plain,
    /// The package has the tag `needs:first`.
    First,
    /// The package has the tag `needs:second` and a plain tag.
    Second,
}

impl TagKind {
    /// Returns the package's `turbo.json` text, when it has one.
    const fn json_text(self) -> Option<&'static str> {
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

impl TagKind {
    /// Writes the package's `turbo.json` in `directory`, when it has one.
    pub(crate) fn write_tag_file(
        self,
        directory: &Path,
    ) -> Result<(), TestFailure> {
        if let Some(json) = self.json_text() {
            fs::write(directory.join("turbo.json"), json)?;
        }
        Ok(())
    }
}

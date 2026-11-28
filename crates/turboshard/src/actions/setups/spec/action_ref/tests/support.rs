//! The text of a commit.

use std::fmt::Write;

/// The text of a commit from twenty bytes.
pub(super) fn commit(bytes: &[u8; 20]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").ok();
        text
    })
}

/// A name that is fine, or one a path or API call must never see.
#[derive(Debug, Clone, Copy, bolero::TypeGenerator)]
pub(super) enum Name {
    /// A plain name.
    Plain,
    /// `.`.
    Dot,
    /// `..`.
    DotDot,
    /// A dotted name.
    Dotted,
    /// A name with a space.
    Space,
    /// A name with a backslash.
    Backslash,
    /// A name with a percent sign.
    Percent,
    /// A name with a NUL.
    Nul,
}

impl Name {
    /// The name's text.
    pub(super) fn text(self) -> &'static str {
        match self {
            Self::Plain => "acme",
            Self::Dot => ".",
            Self::DotDot => "..",
            Self::Dotted => ".a-b_c.",
            Self::Space => "a b",
            Self::Backslash => "a\\b",
            Self::Percent => "a%2e",
            Self::Nul => "a\0b",
        }
    }
}

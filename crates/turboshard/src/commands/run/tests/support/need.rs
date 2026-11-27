//! What a package's tasks need.

use bolero_generator::TypeGenerator;

/// What a package's tasks need.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum Need {
    /// No setup.
    Nothing,
    /// A setup that fails.
    Boom,
    /// A setup that works.
    Fine,
}

impl Need {
    /// The `needs:` tag of a package's turbo.json, when it has one.
    pub(super) const fn tag(self) -> Option<&'static str> {
        match self {
            Self::Nothing => None,
            Self::Boom => Some("needs:boom"),
            Self::Fine => Some("needs:fine"),
        }
    }
}

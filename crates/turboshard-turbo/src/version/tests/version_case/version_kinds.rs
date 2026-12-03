//! What a generated repository root varies.

use bolero_generator::TypeGenerator;

use crate::version::{LINKED_VERSION, PinSource};

/// Which turbo version a spec or a lockfile names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum NamedVersion {
    /// The version this build links.
    Linked,
    /// Some other version.
    Other,
}

/// What the lockfile holds for a range.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum LockfileKind {
    /// It resolves the range.
    Resolves(NamedVersion),
    /// It has no entry for turbo.
    Lacks,
    /// There is no lockfile.
    Absent,
}

/// What package.json asks of turbo.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum SpecKind {
    /// One exact version.
    Exact(NamedVersion),
    /// A range.
    Range(LockfileKind),
}

/// Which dependency list holds turbo, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum SectionKind {
    /// `devDependencies`.
    Dev,
    /// `dependencies`.
    Prod,
    /// Neither.
    Neither,
}

impl NamedVersion {
    /// The version text.
    pub(super) const fn version_text(self) -> &'static str {
        match self {
            Self::Linked => LINKED_VERSION,
            Self::Other => "1.0.0",
        }
    }
}

impl SectionKind {
    /// The package.json key, and the pin source it gives.
    pub(super) const fn section_key(self) -> (&'static str, PinSource) {
        match self {
            Self::Dev => ("devDependencies", PinSource::DevDependencies),
            Self::Prod | Self::Neither => {
                ("dependencies", PinSource::Dependencies)
            }
        }
    }
}

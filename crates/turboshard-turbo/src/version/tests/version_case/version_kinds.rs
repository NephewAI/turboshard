//! The choices that a generated repository root varies: versions, lockfile,
//! spec and dependency list.

use bolero_generator::TypeGenerator;

use crate::version::{LINKED_VERSION, PinSource};

/// Which turbo version a spec or a lockfile names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum NamedVersion {
    /// The version that this build links.
    Linked,
    /// Some other version.
    Other,
}

/// What the lockfile holds for a range.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum LockfileKind {
    /// The lockfile resolves the range.
    Resolves(NamedVersion),
    /// The lockfile has no entry for turbo.
    Lacks,
    /// There is no lockfile.
    Absent,
}

/// What `package.json` asks of turbo.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum SpecKind {
    /// One exact version.
    Exact(NamedVersion),
    /// A range, which the lockfile must resolve.
    Range(LockfileKind),
}

/// Which dependency list holds turbo, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum SectionKind {
    /// The `devDependencies` list.
    Dev,
    /// The `dependencies` list.
    Prod,
    /// Neither list.
    Neither,
}

impl NamedVersion {
    /// Returns the version text.
    pub(super) const fn version_text(self) -> &'static str {
        match self {
            Self::Linked => LINKED_VERSION,
            Self::Other => "1.0.0",
        }
    }
}

impl SectionKind {
    /// Returns the `package.json` key and the pin source that it gives.
    pub(super) const fn section_key(self) -> (&'static str, PinSource) {
        match self {
            Self::Dev => ("devDependencies", PinSource::DevDependencies),
            Self::Prod | Self::Neither => {
                ("dependencies", PinSource::Dependencies)
            }
        }
    }
}

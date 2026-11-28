//! What a generated repository root varies.

use bolero_generator::TypeGenerator;

use crate::turbo::version::{LINKED, PinSource};

/// Which turbo version a spec or a lockfile names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Which {
    /// The version this build links.
    Linked,
    /// Some other version.
    Other,
}

/// What the lockfile holds for a range.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum Lock {
    /// It resolves the range.
    Resolves(Which),
    /// It has no entry for turbo.
    Lacks,
    /// There is no lockfile.
    Absent,
}

/// What package.json asks of turbo.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum Spec {
    /// One exact version.
    Exact(Which),
    /// A range.
    Range(Lock),
}

/// Which dependency list holds turbo, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Section {
    /// `devDependencies`.
    Dev,
    /// `dependencies`.
    Prod,
    /// Neither.
    Neither,
}

impl Which {
    /// The version text.
    pub(super) const fn text(self) -> &'static str {
        match self {
            Self::Linked => LINKED,
            Self::Other => "1.0.0",
        }
    }
}

impl Section {
    /// The package.json key, and the pin source it gives.
    pub(super) const fn key(self) -> (&'static str, PinSource) {
        match self {
            Self::Dev => ("devDependencies", PinSource::DevDependencies),
            Self::Prod | Self::Neither => {
                ("dependencies", PinSource::Dependencies)
            }
        }
    }
}

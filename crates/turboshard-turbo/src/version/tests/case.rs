//! One generated repository root and what the guard should say about it.

mod files;
mod kinds;

use crate::version::TurboVersion;
use std::fs;

use bolero_generator::TypeGenerator;
use turbopath::AbsoluteSystemPathBuf;

use self::kinds::{Lock, Section, Spec, Which};
use crate::tests::support::Failure;
use crate::version::{PinSource, PinnedVersion, Version, VersionError};

/// A repository root with a package.json and maybe a lockfile.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) struct Case {
    /// The list holding turbo.
    section: Section,
    /// What it asks for.
    spec: Spec,
}

/// What the guard said about a case.
#[derive(Debug)]
pub(super) struct Said {
    /// What `Version::pinned` returned.
    pub(super) pinned: Result<PinnedVersion, VersionError>,
    /// What `Version::check` returned.
    pub(super) checked: Result<(), VersionError>,
}

impl Case {
    /// Writes the root and asks the guard twice.
    pub(super) fn ask(self) -> Result<Said, Failure> {
        let dir = tempfile::tempdir()?;
        fs::write(dir.path().join("package.json"), self.package_json())?;
        if let Some(lock) = self.lockfile() {
            fs::write(dir.path().join("pnpm-lock.yaml"), lock)?;
        }
        let root = AbsoluteSystemPathBuf::try_from(dir.path())?;
        let pinned = Version::pinned_version(&root);
        Ok(Said {
            pinned,
            checked: Version::check(&root),
        })
    }

    /// Whether the guard should refuse the pin.
    pub(super) fn mismatches(self) -> bool {
        let named = match self.spec {
            Spec::Exact(which) | Spec::Range(Lock::Resolves(which)) => {
                Some(which)
            }
            Spec::Range(_) => None,
        };
        self.section != Section::Neither && named == Some(Which::Other)
    }

    /// Whether `pinned` is what the case's files say.
    pub(super) fn agrees(
        self,
        pinned: &Result<PinnedVersion, VersionError>,
    ) -> bool {
        use Lock::{Absent, Lacks, Resolves};
        let (_, direct) = self.section.key();
        match (self.section, self.spec, pinned) {
            (_, Spec::Exact(which), Ok(found)) => {
                found.source == direct
                    && found.version == TurboVersion::from(which.text())
            }
            (_, Spec::Range(Resolves(which)), Ok(found)) => {
                let name = String::from("pnpm-lock.yaml");
                found.source == PinSource::Lockfile(name)
                    && found.version == TurboVersion::from(which.text())
            }
            (Section::Neither, _, Err(VersionError::NoTurbo))
            | (_, Spec::Range(Lacks), Err(_))
            | (_, Spec::Range(Absent), Err(VersionError::Lockfile(_))) => true,
            _ => false,
        }
    }
}

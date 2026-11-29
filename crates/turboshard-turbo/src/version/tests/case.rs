//! One generated repository root and what the guard should say about it.

mod files;
mod kinds;

use crate::version::TurboVersion;
use std::fs;

use bolero_generator::TypeGenerator;
use turbopath::AbsoluteSystemPathBuf;

use self::kinds::{LockfileKind, SectionKind, SpecKind, WhichFile};
use crate::tests::support::TestFailure;
use crate::version::{PinSource, PinnedVersion, VersionError, VersionGuard};

/// A repository root with a package.json and maybe a lockfile.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) struct VersionCase {
    /// The list holding turbo.
    section: SectionKind,
    /// What it asks for.
    spec: SpecKind,
}

/// What the guard said about a case.
#[derive(Debug)]
pub(super) struct VersionAnswer {
    /// What `VersionGuard::pinned` returned.
    pub(super) pinned: Result<PinnedVersion, VersionError>,
    /// What `VersionGuard::check` returned.
    pub(super) checked: Result<(), VersionError>,
}

impl VersionCase {
    /// Writes the root and asks the guard twice.
    pub(super) fn ask_version_check(
        self,
    ) -> Result<VersionAnswer, TestFailure> {
        let dir = tempfile::tempdir()?;
        fs::write(dir.path().join("package.json"), self.package_json())?;
        if let Some(lock) = self.lockfile_text() {
            fs::write(dir.path().join("pnpm-lock.yaml"), lock)?;
        }
        let root = AbsoluteSystemPathBuf::try_from(dir.path())?;
        let pinned = VersionGuard::pinned_version(&root);
        Ok(VersionAnswer {
            pinned,
            checked: VersionGuard::check_linked_version(&root),
        })
    }

    /// Whether the guard should refuse the pin.
    pub(super) fn has_mismatch(self) -> bool {
        let named = match self.spec {
            SpecKind::Exact(which)
            | SpecKind::Range(LockfileKind::Resolves(which)) => Some(which),
            SpecKind::Range(_) => None,
        };
        self.section != SectionKind::Neither && named == Some(WhichFile::Other)
    }

    /// Whether `pinned` is what the case's files say.
    pub(super) fn agrees_with_pin(
        self,
        pinned: &Result<PinnedVersion, VersionError>,
    ) -> bool {
        use LockfileKind::{Absent, Lacks, Resolves};
        let (_, direct) = self.section.section_key();
        match (self.section, self.spec, pinned) {
            (_, SpecKind::Exact(which), Ok(found)) => {
                found.source == direct
                    && found.version == TurboVersion::from(which.version_text())
            }
            (_, SpecKind::Range(Resolves(which)), Ok(found)) => {
                let name = String::from("pnpm-lock.yaml");
                found.source == PinSource::Lockfile(name)
                    && found.version == TurboVersion::from(which.version_text())
            }
            (SectionKind::Neither, _, Err(VersionError::NoTurbo))
            | (_, SpecKind::Range(Lacks), Err(_))
            | (_, SpecKind::Range(Absent), Err(VersionError::Lockfile(_))) => {
                true
            }
            _ => false,
        }
    }
}

//! One generated repository root and what its pin should be.

mod repository_files;
mod version_kinds;

use crate::version::TurboVersion;
use std::fs;

use bolero_generator::TypeGenerator;
use turbopath::AbsoluteSystemPathBuf;

use self::version_kinds::{LockfileKind, NamedVersion, SectionKind, SpecKind};
use crate::tests::support::TestFailure;
use crate::version::{PinSource, PinnedVersion, VersionError};

/// A repository root with a package.json and maybe a lockfile.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) struct VersionCase {
    /// The list holding turbo.
    section: SectionKind,
    /// What it asks for.
    spec: SpecKind,
}

/// What reading and checking a case's pin gave.
#[derive(Debug)]
pub(super) struct VersionAnswer {
    /// What reading the pin returned.
    pub(super) pinned: Result<PinnedVersion, VersionError>,
    /// What checking the pin against the linked version returned.
    pub(super) checked: Result<(), VersionError>,
}

impl VersionCase {
    /// Writes the root, reads the pin and checks it.
    pub(super) fn ask_version_check(
        self,
    ) -> Result<VersionAnswer, TestFailure> {
        let dir = tempfile::tempdir()?;
        fs::write(dir.path().join("package.json"), self.package_json())?;
        if let Some(lock) = self.lockfile_text() {
            fs::write(dir.path().join("pnpm-lock.yaml"), lock)?;
        }
        let root = AbsoluteSystemPathBuf::try_from(dir.path())?;
        let pinned = PinnedVersion::read_from_repository(&root);
        let checked = PinnedVersion::read_from_repository(&root)
            .and_then(|pin| pin.ensure_is_linked());
        Ok(VersionAnswer { pinned, checked })
    }

    /// Whether the pin should be refused.
    pub(super) fn has_mismatch(self) -> bool {
        let named = match self.spec {
            SpecKind::Exact(which)
            | SpecKind::Range(LockfileKind::Resolves(which)) => Some(which),
            SpecKind::Range(_) => None,
        };
        self.section != SectionKind::Neither
            && named == Some(NamedVersion::Other)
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

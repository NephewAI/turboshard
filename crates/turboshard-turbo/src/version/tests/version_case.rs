//! One generated repository root, and what its pinned turbo version should be.

mod repository_files;
mod version_kinds;

use std::fs;

use bolero_generator::TypeGenerator;
use turbopath::AbsoluteSystemPathBuf;

use self::version_kinds::{LockfileKind, NamedVersion, SectionKind, SpecKind};
use crate::TurboError;
use crate::tests::support::TestFailure;
use crate::version::{PinSource, PinnedVersion};

/// A repository root with a `package.json` and maybe a lockfile.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) struct VersionCase {
    /// The dependency list that holds turbo.
    section: SectionKind,
    /// What the dependency asks for.
    spec: SpecKind,
}

/// A repository root on disk, which lives as long as this value does.
#[derive(Debug)]
pub(super) struct WrittenRoot {
    /// The temporary directory that holds the root.
    _dir: tempfile::TempDir,
    /// The root as an absolute path that turbo takes.
    root: AbsoluteSystemPathBuf,
}

impl WrittenRoot {
    /// Reads the repository's pinned turbo version.
    pub(super) fn read_pin(&self) -> Result<PinnedVersion, TurboError> {
        PinnedVersion::read_from_repository(&self.root)
    }
}

impl VersionCase {
    /// Writes the repository root that the case describes.
    pub(super) fn write_root(self) -> Result<WrittenRoot, TestFailure> {
        let dir = tempfile::tempdir()?;
        fs::write(dir.path().join("package.json"), self.package_json())?;
        if let Some(lock) = self.lockfile_text() {
            fs::write(dir.path().join("pnpm-lock.yaml"), lock)?;
        }
        let root = AbsoluteSystemPathBuf::try_from(dir.path())?;
        Ok(WrittenRoot { _dir: dir, root })
    }

    /// Reports whether the pin should be refused as not linked.
    pub(super) fn has_mismatch(self) -> bool {
        let named = match self.spec {
            SpecKind::Exact(which)
            | SpecKind::Range(LockfileKind::Resolves(which)) => Some(which),
            SpecKind::Range(_) => None,
        };
        self.section != SectionKind::Neither
            && named == Some(NamedVersion::Other)
    }

    /// Reports whether `pinned` is what the case's files say.
    pub(super) fn agrees_with_pin(
        self,
        pinned: &Result<PinnedVersion, TurboError>,
    ) -> bool {
        use LockfileKind::{Absent, Lacks, Resolves};
        let (_, direct) = self.section.section_key();
        match (self.section, self.spec, pinned) {
            (_, SpecKind::Exact(which), Ok(found)) => {
                found.source == direct
                    && semver::Version::parse(which.version_text())
                        .is_ok_and(|version| found.version == version)
            }
            (_, SpecKind::Range(Resolves(which)), Ok(found)) => {
                let name = String::from("pnpm-lock.yaml");
                found.source == PinSource::Lockfile(name)
                    && semver::Version::parse(which.version_text())
                        .is_ok_and(|version| found.version == version)
            }
            (SectionKind::Neither, _, Err(TurboError::NoTurbo))
            | (_, SpecKind::Range(Lacks), Err(_))
            | (_, SpecKind::Range(Absent), Err(TurboError::Lockfile(_))) => {
                true
            }
            _ => false,
        }
    }
}

//! The check itself.

use turbopath::AbsoluteSystemPath;
use turborepo_repository::package_json::PackageJson;
use turborepo_repository::package_manager::PackageManager;

use super::pin_source::PinSource;
use super::pinned::Pinned;
use super::wanted::Wanted;
use super::{Detail, LockfileName, VersionError};
use crate::logging::TurboVersion;

/// The repository's pinned turbo.
#[derive(Debug, Clone, Copy)]
pub struct Version;

impl Version {
    /// Fails unless the repository's turbo is the linked one; reads two files.
    ///
    /// # Examples
    ///
    /// ```
    /// use turbopath::AbsoluteSystemPathBuf;
    /// use turboshard::turbo::version::{Version, VersionError};
    ///
    /// let path = std::path::Path::new("/no/such/repo");
    /// let root = AbsoluteSystemPathBuf::try_from(path)?;
    /// let checked = Version::check(&root);
    /// assert!(matches!(checked, Err(VersionError::PackageJson(_))));
    /// # Ok::<(), turbopath::PathError>(())
    /// ```
    pub fn check(root: &AbsoluteSystemPath) -> Result<(), VersionError> {
        let pinned = Self::pinned(root)?;
        let linked = TurboVersion::linked();
        if pinned.version == linked {
            return Ok(());
        }
        Err(VersionError::Mismatch {
            repo: pinned.version,
            pin: pinned.source,
            linked,
        })
    }

    /// The repository's turbo: the exact pin, else what the lockfile gave.
    pub fn pinned(root: &AbsoluteSystemPath) -> Result<Pinned, VersionError> {
        let path = root.join_component("package.json");
        let package_json = PackageJson::load(&path)
            .map_err(|error| VersionError::PackageJson(Detail::of(&error)))?;
        let wanted = Wanted::of(&package_json)?;
        if wanted.is_exact() {
            let version = TurboVersion::from(wanted.spec);
            return Ok(Pinned {
                version,
                source: wanted.source,
            });
        }
        Self::resolved(root, &package_json, wanted)
    }

    /// What the lockfile resolved the wanted range to.
    fn resolved(
        root: &AbsoluteSystemPath,
        package_json: &PackageJson,
        wanted: Wanted,
    ) -> Result<Pinned, VersionError> {
        let lockfile_error =
            |error: turborepo_repository::package_manager::Error| {
                VersionError::Lockfile(Detail::of(&error))
            };
        let manager =
            PackageManager::read_or_detect_package_manager(package_json, root)
                .map_err(lockfile_error)?;
        let lockfile = manager
            .read_lockfile(root, package_json)
            .map_err(lockfile_error)?;
        let resolved = lockfile
            .resolve_package("", "turbo", &wanted.spec)
            .map_err(|error| VersionError::Lockfile(Detail::of(&error)))?;
        let range = TurboVersion::from(wanted.spec);
        let resolved = resolved.ok_or(VersionError::Unresolved { range })?;
        Ok(Pinned {
            version: TurboVersion::from(resolved.version),
            source: PinSource::Lockfile(LockfileName::from(
                manager.lockfile_name(),
            )),
        })
    }
}

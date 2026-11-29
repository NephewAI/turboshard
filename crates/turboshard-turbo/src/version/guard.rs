//! The check itself.

use crate::version::TurboVersion;
use turbopath::AbsoluteSystemPath;
use turborepo_repository::package_json::PackageJson;
use turborepo_repository::package_manager::PackageManager;

use super::pin_source::PinSource;
use super::pinned::PinnedVersion;
use super::wanted::WantedVersion;
use super::{LINKED, VersionError};

/// The repository's pinned turbo.
#[derive(Debug, Clone, Copy)]
pub struct VersionGuard;

impl VersionGuard {
    /// Fails unless the repository's turbo is the linked one; reads two files.
    ///
    /// # Examples
    ///
    /// ```
    /// use turbopath::AbsoluteSystemPathBuf;
    /// use turboshard_turbo::version::{VersionGuard, VersionError};
    ///
    /// let path = std::path::Path::new("/no/such/repo");
    /// let root = AbsoluteSystemPathBuf::try_from(path)?;
    /// let checked = VersionGuard::check_linked_version(&root);
    /// assert!(matches!(checked, Err(VersionError::PackageJson(_))));
    /// # Ok::<(), turbopath::PathError>(())
    /// ```
    pub fn check_linked_version(
        root: &AbsoluteSystemPath,
    ) -> Result<(), VersionError> {
        let pinned = Self::pinned_version(root)?;
        let linked = TurboVersion::from(LINKED);
        if pinned.version == linked {
            return Ok(());
        }
        Err(VersionError::Mismatch {
            repo: pinned.version.0,
            pin: pinned.source,
            linked: linked.0,
        })
    }

    /// The repository's turbo: the exact pin, else what the lockfile gave.
    pub fn pinned_version(
        root: &AbsoluteSystemPath,
    ) -> Result<PinnedVersion, VersionError> {
        let path = root.join_component("package.json");
        let package_json = PackageJson::load(&path)
            .map_err(|error| VersionError::PackageJson(error.to_string()))?;
        let wanted = WantedVersion::from_package_json(&package_json)?;
        if wanted.is_exact() {
            return Ok(PinnedVersion {
                version: TurboVersion::from(wanted.spec),
                source: wanted.source,
            });
        }
        Self::resolved_version(root, &package_json, wanted)
    }

    /// What the lockfile resolved the wanted range to.
    fn resolved_version(
        root: &AbsoluteSystemPath,
        package_json: &PackageJson,
        wanted: WantedVersion,
    ) -> Result<PinnedVersion, VersionError> {
        let lockfile_error =
            |error: turborepo_repository::package_manager::Error| {
                VersionError::Lockfile(error.to_string())
            };
        let manager =
            PackageManager::read_or_detect_package_manager(package_json, root)
                .map_err(lockfile_error)?;
        let lockfile = manager
            .read_lockfile(root, package_json)
            .map_err(lockfile_error)?;
        let resolved = lockfile
            .resolve_package("", "turbo", &wanted.spec)
            .map_err(|error| VersionError::Lockfile(error.to_string()))?;
        let range = wanted.spec;
        let resolved = resolved.ok_or(VersionError::Unresolved { range })?;
        Ok(PinnedVersion {
            version: TurboVersion::from(resolved.version),
            source: PinSource::Lockfile(String::from(manager.lockfile_name())),
        })
    }
}

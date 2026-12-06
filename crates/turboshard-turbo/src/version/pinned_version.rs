//! The turbo version a repository pins.

use turbopath::AbsoluteSystemPath;
use turborepo_repository::package_json::PackageJson;
use turborepo_repository::package_manager::PackageManager;

use super::VersionError;
use super::pin_source::PinSource;
use super::wanted_version::WantedVersion;

/// The turbo version a repository pins, and where that came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinnedVersion {
    /// The version.
    pub version: semver::Version,
    /// Where it came from.
    pub source: PinSource,
}

impl PinnedVersion {
    /// The repository's turbo: the exact pin, else what the lockfile gave.
    ///
    /// # Examples
    ///
    /// ```
    /// use turbopath::AbsoluteSystemPathBuf;
    /// use turboshard_turbo::version::{PinnedVersion, VersionError};
    ///
    /// let path = std::path::Path::new("/no/such/repo");
    /// let root = AbsoluteSystemPathBuf::try_from(path)?;
    /// let read = PinnedVersion::read_from_repository(&root);
    /// assert!(matches!(read, Err(VersionError::PackageJson(_))));
    /// # Ok::<(), turbopath::PathError>(())
    /// ```
    pub fn read_from_repository(
        root: &AbsoluteSystemPath,
    ) -> Result<Self, VersionError> {
        let path = root.join_component("package.json");
        let package_json = PackageJson::load(&path)
            .map_err(|error| VersionError::PackageJson(error.to_string()))?;
        let wanted = WantedVersion::try_from(&package_json)?;
        let exact = wanted.parse_exact();
        let WantedVersion { spec, source } = wanted;
        exact.map_or_else(
            || Self::resolve_from_lockfile(root, &package_json, spec),
            |version| Ok(Self { version, source }),
        )
    }

    /// The turbo version this build links, from the numbers build.rs stamped.
    #[must_use]
    pub fn read_linked() -> semver::Version {
        let part = |digits: &str| digits.parse().unwrap_or_default();
        semver::Version::new(
            part(env!("TURBOSHARD_TURBO_MAJOR")),
            part(env!("TURBOSHARD_TURBO_MINOR")),
            part(env!("TURBOSHARD_TURBO_PATCH")),
        )
    }

    /// Fails unless the pin is the turbo version this build links.
    pub fn ensure_is_linked(&self) -> Result<(), VersionError> {
        let linked = Self::read_linked();
        if self.version == linked {
            return Ok(());
        }
        Err(VersionError::Mismatch {
            repo: self.version.clone(),
            pin: self.source.clone(),
            linked,
        })
    }

    /// What the lockfile resolved the wanted range to.
    fn resolve_from_lockfile(
        root: &AbsoluteSystemPath,
        package_json: &PackageJson,
        spec: String,
    ) -> Result<Self, VersionError> {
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
            .resolve_package("", "turbo", &spec)
            .map_err(|error| VersionError::Lockfile(error.to_string()))?;
        let range = spec;
        let resolved = resolved.ok_or(VersionError::Unresolved { range })?;
        Ok(Self {
            version: semver::Version::parse(&resolved.version)
                .map_err(|error| VersionError::Lockfile(error.to_string()))?,
            source: PinSource::Lockfile(String::from(manager.lockfile_name())),
        })
    }
}

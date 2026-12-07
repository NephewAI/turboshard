//! Reads the turbo version a repository pins and checks it against the linked
//! one.

use turbopath::AbsoluteSystemPath;
use turborepo_repository::package_json::PackageJson;
use turborepo_repository::package_manager::PackageManager;

use super::source::PinSource;
use super::wanted::WantedVersion;
use crate::TurboError;

/// # Pinned Turbo Version
///
/// The turbo version that a repository pins, and the place it was read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinnedVersion {
    /// The pinned turbo version.
    pub version: semver::Version,
    /// The place the version was read from.
    pub source: PinSource,
}

impl PinnedVersion {
    /// # Read Pinned Version
    ///
    /// Reads the repository's turbo version from the root `package.json`. An
    /// exact version is taken as it is, and a range is resolved through the
    /// lockfile.
    ///
    /// # Examples
    ///
    /// ```
    /// use turbopath::AbsoluteSystemPathBuf;
    /// use turboshard_turbo::TurboError;
    /// use turboshard_turbo::PinnedVersion;
    ///
    /// let path = std::path::Path::new("/no/such/repo");
    /// let root = AbsoluteSystemPathBuf::try_from(path)?;
    /// let read = PinnedVersion::read_from_repository(&root);
    /// assert!(matches!(read, Err(TurboError::PackageJson(_))));
    /// # Ok::<(), turbopath::PathError>(())
    /// ```
    pub fn read_from_repository(
        root: &AbsoluteSystemPath,
    ) -> Result<Self, TurboError> {
        let path = root.join_component("package.json");
        let package_json = PackageJson::load(&path)
            .map_err(|error| TurboError::PackageJson(error.to_string()))?;
        let wanted = WantedVersion::try_from(&package_json)?;
        let exact = wanted.parse_exact();
        let WantedVersion { spec, source } = wanted;
        exact.map_or_else(
            || Self::resolve_from_lockfile(root, &package_json, spec),
            |version| Ok(Self { version, source }),
        )
    }

    /// # Read Linked Version
    ///
    /// Returns the turbo version this build links, from the numbers that
    /// `build.rs` stamped.
    #[must_use]
    pub fn read_linked() -> semver::Version {
        let part = |digits: &str| digits.parse().unwrap_or_default();
        semver::Version::new(
            part(env!("TURBOSHARD_TURBO_MAJOR")),
            part(env!("TURBOSHARD_TURBO_MINOR")),
            part(env!("TURBOSHARD_TURBO_PATCH")),
        )
    }

    /// # Ensure Pin Is Linked
    ///
    /// Fails with a version mismatch unless the pin equals the turbo version
    /// this build links.
    pub fn ensure_is_linked(&self) -> Result<(), TurboError> {
        let linked = Self::read_linked();
        if self.version == linked {
            return Ok(());
        }
        Err(TurboError::VersionMismatch {
            repo: self.version.clone(),
            pin: self.source.clone(),
            linked,
        })
    }

    /// Resolves the wanted range to a version through the repository's
    /// lockfile.
    fn resolve_from_lockfile(
        root: &AbsoluteSystemPath,
        package_json: &PackageJson,
        spec: String,
    ) -> Result<Self, TurboError> {
        let lockfile_error =
            |error: turborepo_repository::package_manager::Error| {
                TurboError::Lockfile(error.to_string())
            };
        let manager =
            PackageManager::read_or_detect_package_manager(package_json, root)
                .map_err(lockfile_error)?;
        let lockfile = manager
            .read_lockfile(root, package_json)
            .map_err(lockfile_error)?;
        let resolved = lockfile
            .resolve_package("", "turbo", &spec)
            .map_err(|error| TurboError::Lockfile(error.to_string()))?;
        let range = spec;
        let resolved = resolved.ok_or(TurboError::UnresolvedTurbo { range })?;
        Ok(Self {
            version: semver::Version::parse(&resolved.version)
                .map_err(|error| TurboError::Lockfile(error.to_string()))?,
            source: PinSource::Lockfile(String::from(manager.lockfile_name())),
        })
    }
}

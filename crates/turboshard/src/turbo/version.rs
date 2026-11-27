//! The version guard: the repository's turbo must be the turbo this build links.

use std::fmt;

use turbopath::AbsoluteSystemPath;
use turborepo_repository::package_json::PackageJson;
use turborepo_repository::package_manager::PackageManager;

use crate::exit::{Classified, Exit};
use crate::logging::TurboVersion;

/// The turbo version this build links, stamped by build.rs.
pub(crate) const LINKED: &str = env!("TURBOSHARD_TURBO_VERSION");

text_type!(
    /// The lockfile's file name, such as `pnpm-lock.yaml`.
    LockfileName
);

text_type!(
    /// What the filesystem, the lockfile or turbo said.
    Detail
);

text_type!(
    /// A line of advice for the person who reads the error.
    Advice
);

/// Where the repository's turbo version came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinSource {
    /// `devDependencies.turbo` in the root package.json.
    DevDependencies,
    /// `dependencies.turbo` in the root package.json.
    Dependencies,
    /// The version a lockfile resolved a range to.
    Lockfile(LockfileName),
}

/// Why the guard refused.
#[derive(Debug, thiserror::Error)]
pub enum VersionError {
    /// The root package.json does not parse.
    #[error("couldn't read the root package.json: {0}")]
    PackageJson(Detail),
    /// The repository has no turbo dependency.
    #[error(
        "the repository has no turbo dependency: package.json lists none in devDependencies or dependencies"
    )]
    NoTurbo,
    /// The package manager or its lockfile couldn't be read.
    #[error("couldn't resolve turbo from the lockfile: {0}")]
    Lockfile(Detail),
    /// The lockfile has no entry for the range.
    #[error("the lockfile has no resolution for turbo {range}")]
    Unresolved {
        /// The range package.json asks for.
        range: TurboVersion,
    },
    /// The repository's turbo is not the linked one.
    #[error(
        "turbo version mismatch: the repository pins turbo {repo} ({pin}), and this build links turbo {linked}"
    )]
    Mismatch {
        /// The repository's version.
        repo: TurboVersion,
        /// Where it came from.
        pin: PinSource,
        /// The linked version.
        linked: TurboVersion,
    },
}

impl fmt::Display for PinSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DevDependencies => {
                f.write_str("package.json devDependencies.turbo")
            }
            Self::Dependencies => {
                f.write_str("package.json dependencies.turbo")
            }
            Self::Lockfile(name) => write!(f, "resolved in {name}"),
        }
    }
}

impl Classified for VersionError {
    fn exit(&self) -> Exit {
        Exit::Turbo
    }
}

impl VersionError {
    /// What to do about it, for color-eyre's suggestion.
    #[must_use]
    pub fn suggestion(&self) -> Option<Advice> {
        let Self::Mismatch { repo, .. } = self else {
            return None;
        };
        Some(Advice::from(format!(
            "no release has a {repo} build yet. Builds follow each turbo release within a day; then update the action's pin"
        )))
    }
}

impl TurboVersion {
    /// The turbo version this build links.
    #[must_use]
    pub fn linked() -> Self {
        Self::from(LINKED)
    }
}

/// The turbo dependency a package.json asks for.
struct Wanted {
    /// The range or exact version.
    spec: String,
    /// Which dependency list holds it.
    source: PinSource,
}

impl Wanted {
    /// The root package.json's turbo dependency, dev before prod.
    fn of(package_json: &PackageJson) -> Result<Self, VersionError> {
        let dev = package_json.dev_dependencies.as_ref();
        let prod = package_json.dependencies.as_ref();
        let found = [
            (dev, PinSource::DevDependencies),
            (prod, PinSource::Dependencies),
        ]
        .into_iter()
        .find_map(|(list, source)| {
            let spec = list?.get("turbo")?.clone();
            Some(Self { spec, source })
        });
        found.ok_or(VersionError::NoTurbo)
    }

    /// Whether the spec names one version, as `2.11.13` does and `^2.11.13` doesn't.
    fn is_exact(&self) -> bool {
        semver::Version::parse(&self.spec).is_ok()
    }
}

/// The turbo version a repository pins, and where that came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pinned {
    /// The version.
    pub version: TurboVersion,
    /// Where it came from.
    pub source: PinSource,
}

impl Detail {
    /// The text of `error`.
    fn of(error: &impl fmt::Display) -> Self {
        Self::from(error.to_string())
    }
}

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

    /// The repository's turbo: the exact pin, else what the lockfile resolved.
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

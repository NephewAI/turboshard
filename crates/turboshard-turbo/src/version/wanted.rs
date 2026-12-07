//! The turbo dependency that a root `package.json` asks for.

use turborepo_repository::package_json::PackageJson;

use super::source::PinSource;
use crate::TurboError;

/// The turbo dependency that a root `package.json` asks for, before it is
/// resolved to a version.
pub(super) struct WantedVersion {
    /// The semver range or exact version string from `package.json`.
    pub(super) spec: String,
    /// The dependency list that holds the entry.
    pub(super) source: PinSource,
}

impl TryFrom<&PackageJson> for WantedVersion {
    type Error = TurboError;

    /// Reads the root `package.json`'s turbo dependency, looking in
    /// `devDependencies` before `dependencies`.
    fn try_from(package_json: &PackageJson) -> Result<Self, Self::Error> {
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
        found.ok_or(TurboError::NoTurbo)
    }
}

impl WantedVersion {
    /// Returns the version when the spec names one exactly, so `2.11.13` does
    /// and `^2.11.13` does not.
    pub(super) fn parse_exact(&self) -> Option<semver::Version> {
        semver::Version::parse(&self.spec).ok()
    }
}

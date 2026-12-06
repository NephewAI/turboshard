//! The turbo dependency a package.json asks for.

use turborepo_repository::package_json::PackageJson;

use super::VersionError;
use super::pin_source::PinSource;

/// The turbo dependency a package.json asks for.
pub(super) struct WantedVersion {
    /// The range or exact version.
    pub(super) spec: String,
    /// Which dependency list holds it.
    pub(super) source: PinSource,
}

impl TryFrom<&PackageJson> for WantedVersion {
    type Error = VersionError;

    /// The root package.json's turbo dependency, dev before prod.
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
        found.ok_or(VersionError::NoTurbo)
    }
}

impl WantedVersion {
    /// The version the spec names, if it names one: `2.11.13` does, `^2.11.13` not.
    pub(super) fn parse_exact(&self) -> Option<semver::Version> {
        semver::Version::parse(&self.spec).ok()
    }
}

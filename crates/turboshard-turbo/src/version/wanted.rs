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

impl WantedVersion {
    /// The root package.json's turbo dependency, dev before prod.
    pub(super) fn from_package_json(
        package_json: &PackageJson,
    ) -> Result<Self, VersionError> {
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

    /// Whether the spec names one version: `2.11.13` does, `^2.11.13` not.
    pub(super) fn is_exact(&self) -> bool {
        semver::Version::parse(&self.spec).is_ok()
    }
}

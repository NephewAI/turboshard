//! What turbo's cache reads from the environment.

use std::path::PathBuf;
use turboshard_turbo::TurboError;

use secrecy::ExposeSecret;

use turboshard_turbo::cache::RemoteCache;
use turboshard_turbo::settings::TurboSettings;

use super::ProcessEnvironment;

impl ProcessEnvironment {
    /// The `TURBO_*` variables turbo's config reads that are set.
    #[must_use]
    pub fn turbo_settings(&self) -> TurboSettings {
        let given = TurboSettings::FORWARDED_NAMES.iter().filter_map(|name| {
            let name = String::from(*name);
            let value = self.read_secret(&name)?;
            Some((name, String::from(value.expose_secret())))
        });
        given.into_iter().collect::<TurboSettings>()
    }

    /// The cache the `TURBO_*` variables name, staged in `staging`.
    pub fn connect_cache(
        &self,
        staging: PathBuf,
    ) -> Result<RemoteCache, TurboError> {
        RemoteCache::connect_remote_cache(&self.turbo_settings(), staging)
    }
}

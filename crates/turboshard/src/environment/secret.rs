//! Secrets from the environment, and the turbo cache built from them.

use std::path::PathBuf;

use secrecy::{ExposeSecret, SecretString};
use turboshard_config::StepInput;
use turboshard_turbo::{RemoteCache, TurboError, TurboSettings};

use super::ProcessEnvironment;

impl ProcessEnvironment {
    /// The variable named, for a pool's `token-env`; the rest stays private.
    #[must_use]
    pub fn read_secret(&self, name: &String) -> Option<SecretString> {
        self.vars
            .get_value(name)
            .map(|value| SecretString::from(value.clone()))
    }

    /// The `github-token` input, which the action defaults to the job's token.
    #[must_use]
    pub fn github_token(&self) -> Option<SecretString> {
        let token = self.inputs.get_input(&StepInput::from("github-token"))?;
        Some(SecretString::from(token.clone()))
    }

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

#[cfg(test)]
mod tests;

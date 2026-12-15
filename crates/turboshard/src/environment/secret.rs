//! The accessors for secret environment values, and the turbo remote cache that
//! they configure.

use std::path::{Path, PathBuf};

use secrecy::{ExposeSecret, SecretString};
use turboshard_config::StepInput;
use turboshard_turbo::{
    CacheConnections, RemoteCache, TurboError, TurboSettings,
};

use super::ProcessEnvironment;

/// # Actions Cache Credentials
///
/// What a JavaScript action step gets to reach the Actions cache service: its
/// address and the job runtime token.
#[derive(Debug, Clone)]
pub struct ActionsCacheCredentials {
    /// The service address, from `ACTIONS_RESULTS_URL`, or from
    /// `ACTIONS_CACHE_URL` on a runner without the v2 service.
    pub(crate) endpoint: String,
    /// The job runtime token, from `ACTIONS_RUNTIME_TOKEN`.
    pub(crate) token: SecretString,
}

impl ProcessEnvironment {
    /// # Read Secret
    ///
    /// Returns the variable with this name as a secret, which a runner pool's
    /// `token-env` config key names. Other variables stay private.
    #[must_use]
    pub fn read_secret(&self, name: &String) -> Option<SecretString> {
        self.vars
            .get_value(name)
            .map(|value| SecretString::from(value.clone()))
    }

    /// # GitHub Token
    ///
    /// Returns the `github-token` input as a secret. The action defaults it to
    /// the job's token.
    #[must_use]
    pub fn github_token(&self) -> Option<SecretString> {
        let token = self.inputs.get_input(&StepInput::from("github-token"))?;
        Some(SecretString::from(token.clone()))
    }

    /// # Read Actions Cache Credentials
    ///
    /// Reads the cache service address and token from the step variables, or
    /// `None` when the step has none, as a composite step does.
    #[must_use]
    pub fn read_actions_cache_credentials(
        &self,
    ) -> Option<ActionsCacheCredentials> {
        let var = |name: &str| {
            self.vars.get_value(name).filter(|value| !value.is_empty())
        };
        let endpoint = if var("ACTIONS_CACHE_SERVICE_V2").is_some() {
            var("ACTIONS_RESULTS_URL")
        } else {
            var("ACTIONS_CACHE_URL")
        }?;
        let token = var("ACTIONS_RUNTIME_TOKEN")?;
        Some(ActionsCacheCredentials {
            endpoint: endpoint.clone(),
            token: SecretString::from(token.clone()),
        })
    }

    /// # Turbo Settings
    ///
    /// Collects the `TURBO_*` variables that turbo's config reads and that are
    /// set.
    #[must_use]
    pub fn turbo_settings(&self) -> TurboSettings {
        let given = TurboSettings::FORWARDED_NAMES.iter().filter_map(|name| {
            let name = String::from(*name);
            let value = self.read_secret(&name)?;
            Some((name, String::from(value.expose_secret())))
        });
        given.into_iter().collect::<TurboSettings>()
    }

    /// # Connect Remote Cache
    ///
    /// Connects to the remote cache that the `TURBO_*` variables name, staging
    /// its downloads in the `staging` directory.
    pub fn connect_cache(
        &self,
        staging: PathBuf,
    ) -> Result<RemoteCache, TurboError> {
        RemoteCache::connect_remote_cache(&self.turbo_settings(), staging)
    }

    /// # Open Cache Connections
    ///
    /// Builds the HTTP client for the remote cache that the `TURBO_*`
    /// variables name, which the graph load and the connection warm-up share.
    pub fn open_cache_connections(
        &self,
        staging: &Path,
    ) -> Result<CacheConnections, TurboError> {
        CacheConnections::open_connections(&self.turbo_settings(), staging)
    }
}

#[cfg(test)]
mod secret_tests;

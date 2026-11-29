//! The environment as setups and the shard read it.

use std::path::Path;

use super::Environment;
use turboshard_setups::BaseEnv;

impl Environment {
    /// The whole environment, for setups to inherit; it never prints.
    #[must_use]
    pub fn base_env(&self) -> BaseEnv {
        BaseEnv(self.vars.0.clone())
    }

    /// The checkout: `GITHUB_WORKSPACE`.
    #[must_use]
    pub fn workspace(&self) -> Option<&Path> {
        self.run.workspace.as_deref()
    }
}

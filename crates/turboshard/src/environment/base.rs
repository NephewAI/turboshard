//! The environment as setups and the shard read it.

use std::path::Path;

use super::ProcessEnvironment;
use turboshard_setups::BaseEnv;

impl ProcessEnvironment {
    /// The whole environment, for setups to inherit; it never prints.
    #[must_use]
    pub fn base_env(&self) -> BaseEnv {
        BaseEnv(self.vars.0.clone())
    }

    /// The checkout: `GITHUB_WORKSPACE`.
    #[must_use]
    pub fn workspace_path(&self) -> Option<&Path> {
        self.run.workspace.as_deref()
    }
}

//! The environment as setups and the shard read it.

use std::path::Path;

use super::{Environment, Host};
use turboshard_setups::BaseEnv;

impl Environment {
    /// The whole environment, for setups to inherit; it never prints.
    #[must_use]
    pub fn base_env(&self) -> BaseEnv {
        BaseEnv(self.vars.0.clone())
    }

    /// Whether this is a GitHub runner.
    #[must_use]
    pub fn on_github(&self) -> bool {
        self.host == Host::Github
    }

    /// The checkout: `GITHUB_WORKSPACE`, else where the process started.
    #[must_use]
    pub fn workspace(&self) -> Option<&Path> {
        let workspace = self.run.workspace.as_deref();
        workspace.or(self.working_directory.as_deref())
    }
}

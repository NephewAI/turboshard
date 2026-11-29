//! The runner, from the `RUNNER_*` variables.

use turboshard_setups::{RunnerContext, RunnerDebug};

use super::EnvironmentError;
use super::var::Var;
use super::vars::Vars;

impl Vars {
    /// The runner the `RUNNER_*` variables describe.
    pub(super) fn runner_context(
        &self,
    ) -> Result<RunnerContext, EnvironmentError> {
        let debug = self
            .get(Var::RUNNER_DEBUG)
            .is_some_and(|v| v.as_str().trim().parse::<u8>() == Ok(1));
        Ok(RunnerContext {
            os: self.parsed(Var::RUNNER_OS)?,
            arch: self.parsed(Var::RUNNER_ARCH)?,
            temp: self.path(Var::RUNNER_TEMP),
            tool_cache: self.path(Var::RUNNER_TOOL_CACHE),
            name: self.text(Var::RUNNER_NAME),
            debug: if debug {
                RunnerDebug::On
            } else {
                RunnerDebug::Off
            },
        })
    }
}

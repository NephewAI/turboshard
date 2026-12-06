//! The runner, from the `RUNNER_*` variables.

use turboshard_setups::{RunnerContext, RunnerDebug};

use super::EnvironmentError;
use super::captured_vars::CapturedVars;
use super::known_var::KnownVar;

impl CapturedVars {
    /// The runner the `RUNNER_*` variables describe.
    pub(super) fn runner_context(
        &self,
    ) -> Result<RunnerContext, EnvironmentError> {
        let debug = self
            .get_value(KnownVar::RUNNER_DEBUG)
            .is_some_and(|v| v.as_str().trim().parse::<u8>() == Ok(1));
        Ok(RunnerContext {
            os: self.read_parsed(KnownVar::RUNNER_OS)?,
            arch: self.read_parsed(KnownVar::RUNNER_ARCH)?,
            temp: self.read_path(KnownVar::RUNNER_TEMP),
            tool_cache: self.read_path(KnownVar::RUNNER_TOOL_CACHE),
            name: self.read_text(KnownVar::RUNNER_NAME),
            debug: if debug {
                RunnerDebug::On
            } else {
                RunnerDebug::Off
            },
        })
    }
}

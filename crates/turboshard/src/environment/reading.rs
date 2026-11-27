//! Reading the action's inputs as the binary's own.

use ghactions::{ActionTrait, ActionsError};

use super::action::Action;
use crate::environment::{InputName, InputValue, Inputs};

impl std::fmt::Debug for Action {
    /// Prints no field, since `github_token` is a plain string.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Action").finish_non_exhaustive()
    }
}

impl Action {
    /// The inputs as ghactions read them from `INPUT_*`, by name.
    pub(in crate::environment) fn read() -> Result<Inputs, ActionsError> {
        Ok(Self::init()?.into_inputs())
    }

    /// Every input as a name and value, hyphens kept.
    pub(super) fn into_inputs(self) -> Inputs {
        let pairs = [
            ("command", self.command),
            ("config", self.config),
            ("github-token", self.github_token),
            ("profile", self.profile),
            ("max", self.max),
            ("vars", self.vars),
            ("force", self.force),
            ("sample", self.sample),
            ("defer-to", self.defer_to),
            ("verify", self.verify),
            ("explain", self.explain),
            ("shard", self.shard),
            ("results", self.results),
            ("plan-result", self.plan_result),
            ("pass", self.pass),
            ("fail", self.fail),
        ];
        let named = pairs.into_iter().map(|(name, value)| {
            (InputName::from(name), InputValue::from(value))
        });
        named.collect()
    }
}

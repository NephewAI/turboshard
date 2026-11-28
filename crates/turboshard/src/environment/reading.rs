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
    /// The inputs' names, in the order of `into_inputs`.
    pub(super) const INPUT_NAMES: [&'static str; 16] = [
        "command",
        "config",
        "github-token",
        "profile",
        "max",
        "vars",
        "force",
        "sample",
        "defer-to",
        "verify",
        "explain",
        "shard",
        "results",
        "plan-result",
        "pass",
        "fail",
    ];

    /// The inputs as ghactions read them from `INPUT_*`, by name.
    pub(in crate::environment) fn read() -> Result<Inputs, ActionsError> {
        Ok(Self::init()?.into_inputs())
    }

    /// Every input as a name and value, hyphens kept.
    pub(super) fn into_inputs(self) -> Inputs {
        let values = [
            self.command,
            self.config,
            self.github_token,
            self.profile,
            self.max,
            self.vars,
            self.force,
            self.sample,
            self.defer_to,
            self.verify,
            self.explain,
            self.shard,
            self.results,
            self.plan_result,
            self.pass,
            self.fail,
        ];
        let pairs = Self::INPUT_NAMES.into_iter().zip(values);
        let named = pairs.into_iter().map(|(name, value)| {
            (InputName::from(name), InputValue::from(value))
        });
        named.collect()
    }
}

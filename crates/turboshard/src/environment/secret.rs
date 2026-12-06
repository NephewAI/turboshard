//! The values of the environment that must not print.

use turboshard_config::StepInput;
use turboshard_setups::SecretValue;

use super::ProcessEnvironment;

impl ProcessEnvironment {
    /// The variable named, for a pool's `token-env`; the rest stays private.
    #[must_use]
    pub fn read_secret(&self, name: &String) -> Option<SecretValue> {
        self.vars
            .get_value(name)
            .map(|value| SecretValue::from(value.clone()))
    }

    /// The `github-token` input, which the action defaults to the job's token.
    #[must_use]
    pub fn github_token(&self) -> Option<SecretValue> {
        let token = self.inputs.get_input(&StepInput::from("github-token"))?;
        Some(SecretValue::from(token.clone()))
    }
}

#[cfg(test)]
mod tests;

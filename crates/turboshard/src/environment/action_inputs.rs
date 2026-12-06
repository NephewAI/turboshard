//! The action's `INPUT_*` variables, parsed into each command's inputs.

mod input_error;
mod json_input;

use std::collections::BTreeMap;

use serde::de::DeserializeOwned;

pub use self::input_error::InputError;
pub use self::json_input::JsonInput;
use turboshard_config::StepInput;

/// The action's inputs, by name.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct ActionInputs(BTreeMap<StepInput, String>);

impl FromIterator<(String, String)> for ActionInputs {
    fn from_iter<I: IntoIterator<Item = (String, String)>>(pairs: I) -> Self {
        Self(
            pairs
                .into_iter()
                .map(|(name, value)| (StepInput::from(name), value))
                .collect(),
        )
    }
}

impl ActionInputs {
    /// The value of the input named, if the runner set one.
    #[must_use]
    pub fn get_input(&self, name: &StepInput) -> Option<&String> {
        self.0.get(name)
    }

    /// Reads the non-blank inputs, in kebab-case, into a command's inputs.
    ///
    /// # Examples
    ///
    /// ```
    /// use serde::Deserialize;
    /// use turboshard::environment::ActionInputs;
    ///
    /// #[derive(Deserialize)]
    /// #[serde(rename_all = "kebab-case")]
    /// struct Example {
    ///     defer_to: Option<u64>,
    ///     force: bool,
    /// }
    ///
    /// let inputs: ActionInputs = [("defer-to", "45"), ("force", "true")]
    ///     .into_iter()
    ///     .map(|(n, v)| (String::from(n), String::from(v)))
    ///     .collect();
    /// let example: Example = inputs.parse_into().unwrap();
    /// assert_eq!(example.defer_to, Some(45));
    /// assert!(example.force);
    /// ```
    pub fn parse_into<T: DeserializeOwned>(&self) -> Result<T, InputError> {
        let given = self
            .0
            .iter()
            .filter(|(_, value)| !value.as_str().trim().is_empty())
            .map(|(name, value)| {
                let variable = format!("INPUT_{}", name.0.to_uppercase());
                (variable, value.clone())
            });
        Ok(envy::prefixed("INPUT_").from_iter(given)?)
    }
}

impl std::fmt::Debug for ActionInputs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_set().entries(self.0.keys()).finish()
    }
}

#[cfg(test)]
mod tests;

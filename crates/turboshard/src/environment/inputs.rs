//! The action's `INPUT_*` values by name, and their parsing into each command's
//! typed inputs.

mod json_input;

use std::collections::BTreeMap;

use serde::de::DeserializeOwned;

use super::EnvironmentError;

pub use self::json_input::JsonInput;
use turboshard_config::StepInput;

/// # Action Inputs
///
/// The values of the action's inputs, keyed by input name with hyphens. Its
/// debug output lists only the names.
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
    /// # Get Input
    ///
    /// Returns the value of the named input, or `None` when the runner did not
    /// set it.
    #[must_use]
    pub fn get_input(&self, name: &StepInput) -> Option<&String> {
        self.0.get(name)
    }

    /// # Parse Inputs
    ///
    /// Reads the inputs that are not blank, named in kebab-case, into a
    /// command's input type. A blank input counts as absent.
    ///
    /// # Examples
    ///
    /// ```
    /// use serde::Deserialize;
    /// use turboshard::ActionInputs;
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
    pub fn parse_into<T: DeserializeOwned>(
        &self,
    ) -> Result<T, EnvironmentError> {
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
mod inputs_tests;

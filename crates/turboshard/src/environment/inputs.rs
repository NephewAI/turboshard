//! The action's `INPUT_*` variables, parsed into each command's inputs.

mod error;
mod json;

use std::collections::BTreeMap;

use serde::de::DeserializeOwned;

pub use self::error::InputError;
pub use self::json::JsonInput;

text_type!(
    /// An input's name, lower-case with its hyphens, as in `defer-to`.
    InputName
);

text_type!(
    /// An input's value, as the runner set it.
    InputValue
);

/// The action's inputs, by name.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Inputs(BTreeMap<InputName, InputValue>);

impl FromIterator<(InputName, InputValue)> for Inputs {
    fn from_iter<I: IntoIterator<Item = (InputName, InputValue)>>(
        pairs: I,
    ) -> Self {
        Self(pairs.into_iter().collect())
    }
}

impl Inputs {
    /// The value of the input named, if the runner set one.
    #[must_use]
    pub fn get(&self, name: &InputName) -> Option<&InputValue> {
        self.0.get(name)
    }

    /// Reads the non-blank inputs, in kebab-case, into a command's inputs.
    ///
    /// # Examples
    ///
    /// ```
    /// use serde::Deserialize;
    /// use turboshard::environment::{InputName, InputValue, Inputs};
    ///
    /// #[derive(Deserialize)]
    /// #[serde(rename_all = "kebab-case")]
    /// struct Example {
    ///     defer_to: Option<u64>,
    ///     force: bool,
    /// }
    ///
    /// let inputs: Inputs = [("defer-to", "45"), ("force", "true")]
    ///     .into_iter()
    ///     .map(|(n, v)| (InputName::from(n), InputValue::from(v)))
    ///     .collect();
    /// let example: Example = inputs.parse_into().unwrap();
    /// assert_eq!(example.defer_to, Some(45));
    /// assert!(example.force);
    /// ```
    pub fn parse_into<T: DeserializeOwned>(&self) -> Result<T, InputError> {
        let given = self
            .0
            .iter()
            .filter(|(_, value)| !value.as_ref().trim().is_empty())
            .map(|(name, value)| {
                let variable =
                    format!("INPUT_{}", name.as_ref().to_uppercase());
                (variable, value.to_string())
            });
        Ok(envy::prefixed("INPUT_").from_iter(given)?)
    }
}

impl std::fmt::Debug for Inputs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_set().entries(self.0.keys()).finish()
    }
}

#[cfg(test)]
mod tests;

//! The whole environment, which never prints.

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use super::EnvironmentError;
use super::known_var::KnownVar;
use turboshard_plan::EnvVar;

/// The whole environment, which never prints.
#[derive(Clone, Default)]
pub(super) struct CapturedVars(pub(super) BTreeMap<EnvVar, String>);

impl FromIterator<(String, String)> for CapturedVars {
    fn from_iter<I: IntoIterator<Item = (String, String)>>(pairs: I) -> Self {
        Self(
            pairs
                .into_iter()
                .map(|(name, value)| (EnvVar::from(name), value))
                .collect(),
        )
    }
}

impl CapturedVars {
    /// The value of the variable with this name.
    pub(super) fn get_value(&self, name: impl AsRef<str>) -> Option<&String> {
        self.0.get(&EnvVar::from(name.as_ref()))
    }

    /// A variable's text as a string-like type.
    pub(super) fn read_text<T: From<String>>(
        &self,
        var: KnownVar,
    ) -> Option<T> {
        self.get_value(var).map(|value| T::from(value.clone()))
    }

    /// A variable as a path.
    pub(super) fn read_path(&self, var: KnownVar) -> Option<PathBuf> {
        self.get_value(var)
            .map(|value| PathBuf::from(value.as_str()))
    }

    /// A variable parsed into a number or an enum.
    pub(super) fn read_parsed<T>(
        &self,
        var: KnownVar,
    ) -> Result<Option<T>, EnvironmentError>
    where
        T: FromStr,
        T::Err: fmt::Display,
    {
        let parse = |value: &String| {
            value.as_str().parse::<T>().map_err(|error| {
                EnvironmentError::Invalid {
                    name: String::from(var.0),
                    value: value.clone(),
                    reason: error.to_string(),
                }
            })
        };
        self.get_value(var).map(parse).transpose()
    }
}

impl fmt::Debug for CapturedVars {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CapturedVars")
            .field("count", &self.0.len())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;

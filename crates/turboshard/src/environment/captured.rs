//! The captured environment variables, with typed readers that never print the
//! values.

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use super::EnvironmentError;
use super::known::KnownVar;
use turboshard_plan::EnvVar;

/// Every environment variable of the process, keyed by name. Its debug output
/// shows only a count, so no value leaks.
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
    /// Returns the value of the variable with this name, if it is set.
    pub(super) fn get_value(&self, name: impl AsRef<str>) -> Option<&String> {
        self.0.get(&EnvVar::from(name.as_ref()))
    }

    /// Returns a variable's text converted into a string-like type, or `None`
    /// when it is unset.
    pub(super) fn read_text<T: From<String>>(
        &self,
        var: KnownVar,
    ) -> Option<T> {
        self.get_value(var).map(|value| T::from(value.clone()))
    }

    /// Returns a variable's value as a path, or `None` when it is unset.
    pub(super) fn read_path(&self, var: KnownVar) -> Option<PathBuf> {
        self.get_value(var)
            .map(|value| PathBuf::from(value.as_str()))
    }

    /// Parses a variable into a number or an enum. Returns `None` when it is
    /// unset and an error when it does not parse.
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
mod captured_tests;

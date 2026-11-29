//! The whole environment, which never prints.

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use super::EnvironmentError;
use super::var::Var;
use turboshard_setups::VarName;

/// The whole environment, which never prints.
#[derive(Clone, Default)]
pub(super) struct Vars(pub(super) BTreeMap<VarName, String>);

impl FromIterator<(String, String)> for Vars {
    fn from_iter<I: IntoIterator<Item = (String, String)>>(pairs: I) -> Self {
        Self(
            pairs
                .into_iter()
                .map(|(name, value)| (VarName::from(name), value))
                .collect(),
        )
    }
}

impl Vars {
    /// The value of the variable with this name.
    pub(super) fn get(&self, name: impl AsRef<str>) -> Option<&String> {
        self.0.get(name.as_ref())
    }

    /// A variable's text as a string-like type.
    pub(super) fn text<T: From<String>>(&self, var: Var) -> Option<T> {
        self.get(var).map(|value| T::from(value.clone()))
    }

    /// A variable as a path.
    pub(super) fn path(&self, var: Var) -> Option<PathBuf> {
        self.get(var).map(|value| PathBuf::from(value.as_str()))
    }

    /// A variable parsed into a number or an enum.
    pub(super) fn parsed<T>(
        &self,
        var: Var,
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
        self.get(var).map(parse).transpose()
    }
}

impl fmt::Debug for Vars {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Vars")
            .field("count", &self.0.len())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;

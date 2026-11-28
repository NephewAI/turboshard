//! The whole environment, which never prints.

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use super::var::Var;
use super::{EnvironmentError, Reason, VarName, VarValue};

/// The whole environment, which never prints.
#[derive(Clone, Default)]
pub(super) struct Vars(pub(super) BTreeMap<VarName, VarValue>);

impl FromIterator<(VarName, VarValue)> for Vars {
    fn from_iter<I: IntoIterator<Item = (VarName, VarValue)>>(
        pairs: I,
    ) -> Self {
        Self(pairs.into_iter().collect())
    }
}

impl Vars {
    /// The value of the variable with this name.
    pub(super) fn get(&self, name: impl AsRef<str>) -> Option<&VarValue> {
        self.0.get(name.as_ref())
    }

    /// A variable's text as a string-like type.
    pub(super) fn text<T: From<String>>(&self, var: Var) -> Option<T> {
        self.get(var).map(|value| T::from(value.to_string()))
    }

    /// A variable as a path.
    pub(super) fn path(&self, var: Var) -> Option<PathBuf> {
        self.get(var).map(|value| PathBuf::from(value.as_ref()))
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
        let parse = |value: &VarValue| {
            value.as_ref().parse::<T>().map_err(|error| {
                EnvironmentError::Invalid {
                    name: VarName::from(var.0),
                    value: value.clone(),
                    reason: Reason::from(error.to_string()),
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

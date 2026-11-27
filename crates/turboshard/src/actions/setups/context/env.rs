//! The environment setups inherit.

use std::collections::BTreeMap;
use std::fmt;

use crate::environment::{VarName, VarValue};

/// The environment setups inherit: the run step's own, every variable.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct BaseEnv(pub BTreeMap<VarName, VarValue>);

/// The environment a process starts with.
pub(in super::super) type ProcessEnv = BTreeMap<VarName, VarValue>;

impl fmt::Debug for BaseEnv {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "BaseEnv({} variables)", self.0.len())
    }
}

impl FromIterator<(VarName, VarValue)> for BaseEnv {
    fn from_iter<I: IntoIterator<Item = (VarName, VarValue)>>(
        pairs: I,
    ) -> Self {
        Self(pairs.into_iter().collect())
    }
}

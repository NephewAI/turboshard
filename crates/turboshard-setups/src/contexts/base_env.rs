//! The environment setups inherit.

use std::collections::BTreeMap;
use std::fmt;
use turboshard_plan::EnvVar;

/// The environment setups inherit: the run step's own, every variable.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct BaseEnv(pub BTreeMap<EnvVar, String>);

/// The environment a process starts with.
pub(in super::super) type ProcessEnv = BTreeMap<EnvVar, String>;

impl fmt::Debug for BaseEnv {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "BaseEnv({} variables)", self.0.len())
    }
}

impl FromIterator<(String, String)> for BaseEnv {
    fn from_iter<I: IntoIterator<Item = (String, String)>>(pairs: I) -> Self {
        Self(
            pairs
                .into_iter()
                .map(|(name, text)| (EnvVar::from(name), text))
                .collect(),
        )
    }
}

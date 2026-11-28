//! Capabilities: what a task needs and a pool has or sets up.

use std::collections::{BTreeMap, BTreeSet};

use bolero_generator::{TypeGenerator, produce};

use crate::names::{BuiltinHost, CapName};
use crate::time::Seconds;

/// How a shard gets a capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum CapabilityKind {
    /// The runner must already have it.
    Host,
    /// The shard sets it up, which takes this long.
    Setup(Seconds),
}

/// The config's capabilities, with the built-in hosts understood.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{CapName, Capabilities, CapabilityKind};
///
/// let capabilities = Capabilities::default();
/// let linux = capabilities.kind(&CapName::from("linux"));
/// assert_eq!(linux, Some(CapabilityKind::Host));
/// assert_eq!(capabilities.kind(&CapName::from("browser")), None);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct Capabilities {
    /// Capabilities the config defines; a built-in's entry replaces it.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=6))]
    pub defined: BTreeMap<CapName, CapabilityKind>,
}

impl Capabilities {
    /// What a name is, or none when no capability has it.
    #[must_use]
    pub fn kind(&self, name: &CapName) -> Option<CapabilityKind> {
        let builtin = BuiltinHost::ALL.iter().any(|host| host.name() == *name);
        let host = builtin.then_some(CapabilityKind::Host);
        self.defined.get(name).copied().or(host)
    }

    /// Every capability name, sorted.
    #[must_use]
    pub fn names(&self) -> Vec<CapName> {
        let builtin = BuiltinHost::ALL.iter().map(|host| host.name());
        let defined = self.defined.keys().cloned();
        let names: BTreeSet<CapName> = builtin.chain(defined).collect();
        names.into_iter().collect()
    }

    /// The setup capabilities, with their setup time.
    pub fn setups(&self) -> impl Iterator<Item = (&CapName, Seconds)> {
        self.defined.iter().filter_map(|(name, kind)| match kind {
            CapabilityKind::Setup(seconds) => Some((name, *seconds)),
            CapabilityKind::Host => None,
        })
    }
}

#[cfg(test)]
mod tests;

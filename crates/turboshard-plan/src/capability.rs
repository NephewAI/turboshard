//! Capabilities: what a task needs and a pool has or sets up.

use std::collections::{BTreeMap, BTreeSet};

use bolero_generator::{TypeGenerator, produce};

use crate::names::{BuiltinHost, CapName};
use crate::time::DurationSeconds;

/// How a shard gets a capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum CapabilityKind {
    /// The runner must already have it.
    Host,
    /// The shard sets it up, which takes this long.
    Setup(DurationSeconds),
}

/// The config's capabilities, with the built-in hosts understood.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{CapName, CapabilitySet, CapabilityKind};
///
/// let capabilities = CapabilitySet::default();
/// let linux = capabilities.capability_kind(&CapName::from("linux"));
/// assert_eq!(linux, Some(CapabilityKind::Host));
/// assert_eq!(capabilities.capability_kind(&CapName::from("browser")), None);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct CapabilitySet {
    /// Capabilities the config defines; a built-in's entry replaces it.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=6))]
    pub defined: BTreeMap<CapName, CapabilityKind>,
}

impl CapabilitySet {
    /// What a name is, or none when no capability has it.
    #[must_use]
    pub fn capability_kind(&self, name: &CapName) -> Option<CapabilityKind> {
        let builtin = BuiltinHost::ALL.iter().any(|host| host.is_named(name));
        let host = builtin.then_some(CapabilityKind::Host);
        self.defined.get(name).copied().or(host)
    }

    /// Every capability name, sorted.
    #[must_use]
    pub fn capability_names(&self) -> Vec<CapName> {
        let builtin = BuiltinHost::ALL.iter().map(|host| host.cap_name());
        let defined = self.defined.keys().cloned();
        let names: BTreeSet<CapName> = builtin.chain(defined).collect();
        names.into_iter().collect()
    }

    /// The setup capabilities, with their setup time.
    pub fn setup_capabilities(
        &self,
    ) -> impl Iterator<Item = (&CapName, DurationSeconds)> {
        self.defined.iter().filter_map(|(name, kind)| match kind {
            CapabilityKind::Setup(seconds) => Some((name, *seconds)),
            CapabilityKind::Host => None,
        })
    }
}

#[cfg(test)]
mod tests;

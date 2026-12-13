//! Capabilities: what a task needs and what a pool either has or sets up.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};

use crate::names::{BUILTIN_HOSTS, CapName};

/// # Capability Kind
///
/// How a shard gets a capability, either from its host runner or through a
/// setup step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum CapabilityKind {
    /// The runner must already have the capability, so only a pool that lists
    /// it in `has` can serve it.
    Host,
    /// The shard sets the capability up, which takes this long.
    Setup(#[generator((0..3_600u64).map_gen(Duration::from_secs))] Duration),
}

/// # Capability Set
///
/// The capabilities that the config defines, together with the built-in host
/// capabilities `linux`, `macos`, `windows`, `x64` and `arm64`.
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
    /// The capabilities that the config defines. An entry here overrides a
    /// built-in of the same name.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=6))]
    pub defined: BTreeMap<CapName, CapabilityKind>,
    /// The setup capabilities that every task waits for, because turbo needs
    /// them before it can start any task. A name that is not a defined setup
    /// has no effect.
    #[generator(produce::<BTreeSet<_>>().with().len(0usize..=2))]
    pub before_tasks: BTreeSet<CapName>,
}

impl CapabilitySet {
    /// # Capability Lookup
    ///
    /// Returns the kind of the named capability, or `None` when no capability
    /// has that name.
    #[must_use]
    pub fn capability_kind(&self, name: &CapName) -> Option<CapabilityKind> {
        let builtin = BUILTIN_HOSTS.contains(&name.0.as_str());
        let host = builtin.then_some(CapabilityKind::Host);
        self.defined.get(name).copied().or(host)
    }

    /// # Host Capability Check
    ///
    /// Returns whether the named capability is a host capability.
    #[must_use]
    pub fn is_host(&self, name: &CapName) -> bool {
        self.capability_kind(name) == Some(CapabilityKind::Host)
    }

    /// # Capability Names
    ///
    /// Returns every capability name, built-in and defined, in sorted order.
    #[must_use]
    pub fn capability_names(&self) -> Vec<CapName> {
        let builtin = BUILTIN_HOSTS.iter().map(|host| CapName::from(*host));
        let defined = self.defined.keys().cloned();
        let names: BTreeSet<CapName> = builtin.chain(defined).collect();
        names.into_iter().collect()
    }

    /// # Setup Capabilities
    ///
    /// Returns each setup capability with the time its setup takes.
    pub fn setup_capabilities(
        &self,
    ) -> impl Iterator<Item = (&CapName, Duration)> {
        self.defined.iter().filter_map(|(name, kind)| match kind {
            CapabilityKind::Setup(seconds) => Some((name, *seconds)),
            CapabilityKind::Host => None,
        })
    }

    /// # Before-Tasks Setups
    ///
    /// Returns each setup capability that turbo needs before it starts any
    /// task, with the time its setup takes.
    pub fn before_task_setups(
        &self,
    ) -> impl Iterator<Item = (&CapName, Duration)> {
        self.setup_capabilities()
            .filter(|(name, _)| self.before_tasks.contains(*name))
    }
}

#[cfg(test)]
mod capabilities_tests;

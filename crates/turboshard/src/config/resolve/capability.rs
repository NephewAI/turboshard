//! How the planner sees the config's capabilities.

use std::collections::BTreeMap;

use turboshard_plan::{CapName, Capabilities, CapabilityKind, Seconds};

use crate::config::capability::Capability;

impl Capability {
    /// The planner's view of a config's capabilities.
    pub(in crate::config) fn planner_view(
        defined: &BTreeMap<CapName, Self>,
    ) -> Capabilities {
        let defined = defined
            .iter()
            .map(|(name, capability)| (name.clone(), capability.kind()))
            .collect();
        Capabilities { defined }
    }

    /// How the planner sees this capability.
    #[must_use]
    pub fn kind(&self) -> CapabilityKind {
        match self {
            Self::Host => CapabilityKind::Host,
            Self::Action { setup_seconds, .. }
            | Self::Steps { setup_seconds, .. } => {
                CapabilityKind::Setup(*setup_seconds)
            }
        }
    }

    /// What the setup takes, for planning; zero for a host.
    #[must_use]
    pub fn seconds(&self) -> Seconds {
        match self.kind() {
            CapabilityKind::Host => Seconds(0),
            CapabilityKind::Setup(seconds) => seconds,
        }
    }
}

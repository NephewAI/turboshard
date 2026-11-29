//! How the planner sees the config's capabilities.

use std::collections::BTreeMap;

use turboshard_plan::{CapName, CapabilityKind, CapabilitySet};

use crate::capability::ResolvedCapability;

impl ResolvedCapability {
    /// The planner's view of a config's capabilities.
    pub(crate) fn planner_view(
        defined: &BTreeMap<CapName, Self>,
    ) -> CapabilitySet {
        let defined = defined
            .iter()
            .map(|(name, capability)| {
                (name.clone(), capability.capability_kind())
            })
            .collect();
        CapabilitySet { defined }
    }

    /// How the planner sees this capability.
    #[must_use]
    pub fn capability_kind(&self) -> CapabilityKind {
        match self {
            Self::Host => CapabilityKind::Host,
            Self::Action { setup_seconds, .. }
            | Self::Steps { setup_seconds, .. } => {
                CapabilityKind::Setup(*setup_seconds)
            }
        }
    }
}

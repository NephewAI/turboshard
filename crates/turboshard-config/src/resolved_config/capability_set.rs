//! How the planner sees the config's capabilities.

use turboshard_plan::{CapabilityKind, CapabilitySet};

use crate::capability_definition::CapabilityDefinition;
use crate::model::RawConfig;

impl From<&CapabilityDefinition> for CapabilityKind {
    fn from(definition: &CapabilityDefinition) -> Self {
        match definition {
            CapabilityDefinition::Host => Self::Host,
            CapabilityDefinition::Action { setup_seconds, .. }
            | CapabilityDefinition::Steps { setup_seconds, .. } => {
                Self::Setup(*setup_seconds)
            }
        }
    }
}

impl From<&RawConfig> for CapabilitySet {
    fn from(raw: &RawConfig) -> Self {
        let defined = raw
            .capabilities
            .iter()
            .map(|(name, definition)| {
                (name.clone(), CapabilityKind::from(definition))
            })
            .collect();
        Self { defined }
    }
}

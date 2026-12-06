//!How the planner sees the config's capabilities.

use turboshard_plan::{CapabilityKind, CapabilitySet};

use crate::capability_definition::{CapabilityDefinition, CapabilitySource};
use crate::model::RawConfig;

impl From<&CapabilityDefinition> for CapabilityKind {
    fn from(definition: &CapabilityDefinition) -> Self {
        match definition.kind {
            CapabilitySource::Host(_) => Self::Host,
            CapabilitySource::Steps(_) => Self::Setup(definition.setup_seconds),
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

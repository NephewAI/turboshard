//! The conversions from the config's capability definitions into the planner's
//! capability types.

use turboshard_plan::{CapabilityKind, CapabilitySet};

use crate::capability::definition::CapabilityDefinition;
use crate::model::RawConfig;

impl From<&CapabilityDefinition> for CapabilityKind {
    fn from(definition: &CapabilityDefinition) -> Self {
        match definition {
            CapabilityDefinition::Host { .. } => Self::Host,
            CapabilityDefinition::Steps { setup_seconds, .. } => {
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
        Self {
            defined,
            before_tasks: raw.before_tasks.iter().cloned().collect(),
        }
    }
}

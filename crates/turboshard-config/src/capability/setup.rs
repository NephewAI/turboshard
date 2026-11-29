//! A setup: one action, with its inputs and environment.

use std::collections::BTreeMap;
use std::fmt;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use turboshard_plan::EnvVar;

use crate::action_ref::ActionRef;
use crate::step::ScalarText;
use crate::text::StepInput;

/// An action, and the inputs and environment it runs with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema, TypeGenerator)]
#[serde(untagged)]
pub enum CapabilitySetup {
    /// An action with no inputs.
    Action(ActionRef),
    /// An action with inputs or environment.
    Uses(ActionWithInputs),
}

/// The map form of a setup: `{ uses, with, env }`.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(deny_unknown_fields)]
pub struct ActionWithInputs {
    /// The action.
    pub uses: ActionRef,
    /// Its inputs.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub with: BTreeMap<StepInput, ScalarText>,
    /// Environment for it.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub env: BTreeMap<EnvVar, ScalarText>,
}

/// Reads a setup: an action's text, or a map with `uses`.
struct SetupVisitor;

impl<'de> Visitor<'de> for SetupVisitor {
    type Value = CapabilitySetup;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "an action as `$/path` or `owner/repo@<sha>`, or a map with `uses`",
        )
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<CapabilitySetup, E> {
        text.parse().map(CapabilitySetup::Action).map_err(E::custom)
    }

    fn visit_map<A: MapAccess<'de>>(
        self,
        map: A,
    ) -> Result<CapabilitySetup, A::Error> {
        let uses = ActionWithInputs::deserialize(
            de::value::MapAccessDeserializer::new(map),
        )?;
        Ok(CapabilitySetup::Uses(uses))
    }
}

impl<'de> Deserialize<'de> for CapabilitySetup {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        de.deserialize_any(SetupVisitor)
    }
}

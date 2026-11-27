//! What a task can need: a host trait, or a setup the shard runs.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;

use bolero_generator::{TypeGenerator, produce};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use turboshard_plan::{CapName, EnvVar, Seconds};

use super::action_ref::ActionRef;
use super::step::{ScalarText, Step};
use super::text::StepInput;

/// An action, and the inputs and environment it runs with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema, TypeGenerator)]
#[serde(untagged)]
pub enum Setup {
    /// An action with no inputs.
    Action(ActionRef),
    /// An action with inputs or environment.
    Uses(Uses),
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
pub struct Uses {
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

/// A capability: exactly one of a host trait, one action, or steps.
///
/// # Examples
///
/// ```
/// use turboshard::config::Capability;
///
/// let host: Capability = serde_yaml_ng::from_str("host: true").unwrap();
/// assert_eq!(host, Capability::Host);
/// assert!(serde_yaml_ng::from_str::<Capability>("after: [a]").is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum Capability {
    /// The runner has it already: `host: true`.
    Host,
    /// A shard sets it up with one action.
    Action {
        /// The action.
        setup: Setup,
        /// Setups this one starts after.
        #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
        after: Vec<CapName>,
        /// What the setup takes, for planning.
        setup_seconds: Seconds,
    },
    /// A shard sets it up with workflow steps.
    Steps {
        /// The steps.
        #[generator(produce::<Vec<_>>().with().len(1usize..=2))]
        steps: Vec<Step>,
        /// Setups this one starts after.
        #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
        after: Vec<CapName>,
        /// What the setup takes, for planning.
        setup_seconds: Seconds,
    },
}

/// A capability that isn't exactly one of host, setup and steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CapabilityError {
    /// None of the three.
    #[error(
        "a capability needs `host: true`, `setup` or `steps`, and has none; add `setup:` with an action, or `steps:`, or mark it `host: true`"
    )]
    Nothing,
    /// More than one.
    #[error(
        "a capability is exactly one of `host: true`, `setup` and `steps`, and has more than one; keep one"
    )]
    Several,
    /// A host with setup keys.
    #[error(
        "`host: true` takes no `after` or `setup-seconds`; remove them, or use `setup` or `steps`"
    )]
    HostWithSetupKeys,
    /// Steps with none listed.
    #[error("`steps` is empty; list a step, or use `host: true`")]
    NoSteps,
}

/// A capability as written: every key optional.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
struct RawCapability {
    /// `host: true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    host: Option<bool>,
    /// One action.
    #[serde(skip_serializing_if = "Option::is_none")]
    setup: Option<Setup>,
    /// Workflow steps.
    #[serde(skip_serializing_if = "Option::is_none")]
    steps: Option<Vec<Step>>,
    /// Setups to start after.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    after: Vec<CapName>,
    /// Planned setup time.
    #[serde(skip_serializing_if = "Option::is_none")]
    setup_seconds: Option<Seconds>,
}

impl TryFrom<RawCapability> for Capability {
    type Error = CapabilityError;

    fn try_from(raw: RawCapability) -> Result<Self, CapabilityError> {
        let host = raw.host.unwrap_or(false);
        let seconds = raw.setup_seconds;
        let setup_keys = !raw.after.is_empty() || seconds.is_some();
        match (host, raw.setup, raw.steps) {
            (false, None, None) => Err(CapabilityError::Nothing),
            (true, None, None) if setup_keys => {
                Err(CapabilityError::HostWithSetupKeys)
            }
            (true, None, None) => Ok(Self::Host),
            (false, Some(setup), None) => Ok(Self::Action {
                setup,
                after: raw.after,
                setup_seconds: seconds.unwrap_or_default(),
            }),
            (false, None, Some(steps)) if steps.is_empty() => {
                Err(CapabilityError::NoSteps)
            }
            (false, None, Some(steps)) => Ok(Self::Steps {
                steps,
                after: raw.after,
                setup_seconds: seconds.unwrap_or_default(),
            }),
            _ => Err(CapabilityError::Several),
        }
    }
}

impl From<&Capability> for RawCapability {
    fn from(capability: &Capability) -> Self {
        match capability {
            Capability::Host => Self {
                host: Some(true),
                ..Self::default()
            },
            Capability::Action {
                setup,
                after,
                setup_seconds,
            } => Self {
                setup: Some(setup.clone()),
                after: after.clone(),
                setup_seconds: Some(*setup_seconds),
                ..Self::default()
            },
            Capability::Steps {
                steps,
                after,
                setup_seconds,
            } => Self {
                steps: Some(steps.clone()),
                after: after.clone(),
                setup_seconds: Some(*setup_seconds),
                ..Self::default()
            },
        }
    }
}

impl Serialize for Capability {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        RawCapability::from(self).serialize(out)
    }
}

impl<'de> Deserialize<'de> for Capability {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let raw = RawCapability::deserialize(de)?;
        Self::try_from(raw).map_err(de::Error::custom)
    }
}

impl JsonSchema for Capability {
    fn schema_name() -> Cow<'static, str> {
        "Capability".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let shared = SetupKeys::of(generator);
        let setup = generator.subschema_for::<Setup>();
        let steps = generator.subschema_for::<Step>();
        json_schema!({
            "description": "exactly one of `host: true`, `setup` and `steps`",
            "oneOf": [
                {
                    "type": "object",
                    "properties": { "host": { "const": true } },
                    "required": ["host"],
                    "additionalProperties": false
                },
                shared.way("setup", &setup),
                shared.way("steps", &json_schema!({
                    "type": "array", "items": steps, "minItems": 1
                })),
            ]
        })
    }
}

/// The keys a setup and steps capability share, as schemas.
struct SetupKeys {
    /// Setups to start after.
    after: Schema,
    /// Planned setup time.
    seconds: Schema,
}

impl SetupKeys {
    /// The shared keys' schemas.
    fn of(generator: &mut SchemaGenerator) -> Self {
        Self {
            after: generator.subschema_for::<Vec<CapName>>(),
            seconds: generator.subschema_for::<Seconds>(),
        }
    }

    /// A way to write a capability: its own key and the shared keys.
    fn way(&self, key: &str, value: &Schema) -> Schema {
        json_schema!({
            "type": "object",
            "properties": {
                key: value,
                "after": self.after,
                "setup-seconds": self.seconds
            },
            "required": [key],
            "additionalProperties": false
        })
    }
}

/// Reads a setup: an action's text, or a map with `uses`.
struct SetupVisitor;

impl<'de> Visitor<'de> for SetupVisitor {
    type Value = Setup;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "an action as `$/path` or `owner/repo@<sha>`, or a map with `uses`",
        )
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Setup, E> {
        text.parse().map(Setup::Action).map_err(E::custom)
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Setup, A::Error> {
        let uses =
            Uses::deserialize(de::value::MapAccessDeserializer::new(map))?;
        Ok(Setup::Uses(uses))
    }
}

impl<'de> Deserialize<'de> for Setup {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        de.deserialize_any(SetupVisitor)
    }
}

#[cfg(test)]
mod tests;

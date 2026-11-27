//! A fixed fleet's capacity: the one probe that counts its free runners.

use std::borrow::Cow;

use bolero_generator::{TypeGenerator, produce};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use turboshard_plan::{EnvVar, Label};

use super::text::RunnerGroup;

/// Free runners to leave unclaimed.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct Slots(#[generator(0..5u16)] pub u16);

/// What a fleet probe asks GitHub for.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum Probe {
    /// The runners of an org runner group.
    RunnerGroup(RunnerGroup),
    /// The repository's own runners.
    RepoRunners,
}

/// A fixed fleet: runners every run shares, counted by one probe.
///
/// # Examples
///
/// ```
/// use turboshard::config::{Capacity, Probe};
///
/// let capacity: Capacity = serde_yaml_ng::from_str("repo-runners: true").unwrap();
/// assert_eq!(capacity.probe, Probe::RepoRunners);
/// let both = "repo-runners: true\nrunner-group: box";
/// assert!(serde_yaml_ng::from_str::<Capacity>(both).is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Capacity {
    /// The probe.
    pub probe: Probe,
    /// Runners count only when they carry all of these.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub labels: Vec<Label>,
    /// The environment variable holding the probe's token; none uses `github-token`.
    pub token_env: Option<EnvVar>,
    /// Free runners to leave unclaimed.
    pub reserve: Slots,
}

/// A capacity that names no probe, or two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CapacityError {
    /// Neither.
    #[error(
        "a capacity needs a probe, and has none; set `runner-group: <name>` or `repo-runners: true`, or leave `capacity` out for no limit"
    )]
    NoProbe,
    /// Both.
    #[error(
        "a capacity has two probes, `runner-group` and `repo-runners`; keep one"
    )]
    TwoProbes,
}

/// A capacity as written: every key optional.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
struct RawCapacity {
    /// An org runner group.
    #[serde(skip_serializing_if = "Option::is_none")]
    runner_group: Option<RunnerGroup>,
    /// The repository's runners.
    #[serde(skip_serializing_if = "Option::is_none")]
    repo_runners: Option<bool>,
    /// Labels a runner must carry.
    labels: Vec<Label>,
    /// The probe token's variable; empty means none.
    #[serde(skip_serializing_if = "Option::is_none")]
    token_env: Option<EnvVar>,
    /// Free runners to leave unclaimed.
    reserve: Slots,
}

impl TryFrom<RawCapacity> for Capacity {
    type Error = CapacityError;

    fn try_from(raw: RawCapacity) -> Result<Self, CapacityError> {
        let repo = raw.repo_runners.unwrap_or(false);
        let probe = match (raw.runner_group, repo) {
            (None, false) => Err(CapacityError::NoProbe),
            (Some(_), true) => Err(CapacityError::TwoProbes),
            (Some(group), false) => Ok(Probe::RunnerGroup(group)),
            (None, true) => Ok(Probe::RepoRunners),
        }?;
        let token_env = raw.token_env.filter(|name| !name.0.is_empty());
        Ok(Self {
            probe,
            labels: raw.labels,
            token_env,
            reserve: raw.reserve,
        })
    }
}

impl From<&Capacity> for RawCapacity {
    fn from(capacity: &Capacity) -> Self {
        let (runner_group, repo_runners) = match &capacity.probe {
            Probe::RunnerGroup(group) => (Some(group.clone()), None),
            Probe::RepoRunners => (None, Some(true)),
        };
        Self {
            runner_group,
            repo_runners,
            labels: capacity.labels.clone(),
            token_env: capacity.token_env.clone(),
            reserve: capacity.reserve,
        }
    }
}

impl Serialize for Capacity {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        RawCapacity::from(self).serialize(out)
    }
}

impl<'de> Deserialize<'de> for Capacity {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let raw = RawCapacity::deserialize(de)?;
        Self::try_from(raw).map_err(de::Error::custom)
    }
}

impl JsonSchema for Capacity {
    fn schema_name() -> Cow<'static, str> {
        "Capacity".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let shared = Shared::of(generator);
        json_schema!({
            "description": "exactly one of `runner-group` and `repo-runners`",
            "oneOf": [
                shared.probe("runner-group", &generator.subschema_for::<RunnerGroup>()),
                shared.probe("repo-runners", &json_schema!({ "const": true })),
            ]
        })
    }
}

/// The keys every capacity may have, as schemas.
struct Shared {
    /// Labels a runner must carry.
    labels: Schema,
    /// The probe token's variable.
    token: Schema,
    /// Free runners to leave.
    reserve: Schema,
}

impl Shared {
    /// The shared keys' schemas.
    fn of(generator: &mut SchemaGenerator) -> Self {
        Self {
            labels: generator.subschema_for::<Vec<Label>>(),
            token: generator.subschema_for::<EnvVar>(),
            reserve: generator.subschema_for::<Slots>(),
        }
    }

    /// A way to write a capacity: its probe key and the shared keys.
    fn probe(&self, key: &str, value: &Schema) -> Schema {
        json_schema!({
            "type": "object",
            "properties": {
                key: value,
                "labels": self.labels,
                "token-env": self.token,
                "reserve": self.reserve
            },
            "required": [key],
            "additionalProperties": false
        })
    }
}

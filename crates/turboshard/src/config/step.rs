//! Workflow steps as a capability's `steps` holds them.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;

use bolero_generator::{TypeGenerator, produce};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use turboshard_plan::EnvVar;

use super::action_ref::ActionRef;
use super::text::{
    Script, ShellName, StepCondition, StepId, StepInput, StepName,
    WorkingDirectory,
};

/// A scalar a step passes on as text: a string, number or boolean.
#[derive(
    Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, TypeGenerator,
)]
pub struct ScalarText(
    #[generator(produce::<String>().with().chars('a'..='c').len(0usize..=3))]
    pub String,
);

/// What a step does.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum StepAction {
    /// Runs an action.
    Uses {
        /// The action.
        uses: ActionRef,
        /// Its inputs.
        #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
        with: BTreeMap<StepInput, ScalarText>,
    },
    /// Runs a script.
    Run {
        /// The script.
        run: Script,
        /// The shell it runs in.
        shell: Option<ShellName>,
    },
}

/// A workflow step, as a job holds it.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Step {
    /// The id later steps read outputs by.
    pub id: Option<StepId>,
    /// The name shown in the log.
    pub name: Option<StepName>,
    /// The step's `if`.
    pub condition: Option<StepCondition>,
    /// The action or the script.
    pub action: StepAction,
    /// Environment for the step.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub env: BTreeMap<EnvVar, ScalarText>,
    /// The directory it runs in.
    pub working_directory: Option<WorkingDirectory>,
    /// Whether a failure is ignored.
    pub continue_on_error: Option<ScalarText>,
    /// Minutes before it is cancelled.
    pub timeout_minutes: Option<ScalarText>,
}

/// A step that has both or neither of `uses` and `run`, or a key that doesn't fit its kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum StepError {
    /// Neither.
    #[error("a step has neither `uses` nor `run`; give it one")]
    Neither,
    /// Both.
    #[error("a step has both `uses` and `run`; a step is one or the other")]
    Both,
    /// `with` on a script.
    #[error(
        "`with` belongs to a `uses` step; put the values in `env` or remove it"
    )]
    WithOnRun,
    /// `shell` on an action.
    #[error("`shell` belongs to a `run` step; remove it")]
    ShellOnUses,
}

/// A step as written: every key optional.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
struct RawStep {
    /// The id later steps read outputs by.
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<StepId>,
    /// The name shown in the log.
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<StepName>,
    /// The step's `if`.
    #[serde(rename = "if", skip_serializing_if = "Option::is_none")]
    condition: Option<StepCondition>,
    /// An action: `$/path`, or `owner/repo[/path]@<sha>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    uses: Option<ActionRef>,
    /// The action's inputs.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    with: BTreeMap<StepInput, ScalarText>,
    /// A script.
    #[serde(skip_serializing_if = "Option::is_none")]
    run: Option<Script>,
    /// The shell for the script.
    #[serde(skip_serializing_if = "Option::is_none")]
    shell: Option<ShellName>,
    /// Environment for the step.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    env: BTreeMap<EnvVar, ScalarText>,
    /// The directory it runs in.
    #[serde(skip_serializing_if = "Option::is_none")]
    working_directory: Option<WorkingDirectory>,
    /// Whether a failure is ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    continue_on_error: Option<ScalarText>,
    /// Minutes before it is cancelled.
    #[serde(skip_serializing_if = "Option::is_none")]
    timeout_minutes: Option<ScalarText>,
}

impl TryFrom<RawStep> for Step {
    type Error = StepError;

    fn try_from(raw: RawStep) -> Result<Self, StepError> {
        let action = match (raw.uses, raw.run) {
            (None, None) => Err(StepError::Neither),
            (Some(_), Some(_)) => Err(StepError::Both),
            (Some(_), None) if raw.shell.is_some() => {
                Err(StepError::ShellOnUses)
            }
            (None, Some(_)) if !raw.with.is_empty() => {
                Err(StepError::WithOnRun)
            }
            (Some(uses), None) => Ok(StepAction::Uses {
                uses,
                with: raw.with,
            }),
            (None, Some(run)) => Ok(StepAction::Run {
                run,
                shell: raw.shell,
            }),
        }?;
        Ok(Self {
            id: raw.id,
            name: raw.name,
            condition: raw.condition,
            action,
            env: raw.env,
            working_directory: raw.working_directory,
            continue_on_error: raw.continue_on_error,
            timeout_minutes: raw.timeout_minutes,
        })
    }
}

impl From<&Step> for RawStep {
    fn from(step: &Step) -> Self {
        let mut raw = Self {
            id: step.id.clone(),
            name: step.name.clone(),
            condition: step.condition.clone(),
            env: step.env.clone(),
            working_directory: step.working_directory.clone(),
            continue_on_error: step.continue_on_error.clone(),
            timeout_minutes: step.timeout_minutes.clone(),
            ..Self::default()
        };
        match &step.action {
            StepAction::Uses { uses, with } => {
                raw.uses = Some(uses.clone());
                raw.with.clone_from(with);
            }
            StepAction::Run { run, shell } => {
                raw.run = Some(run.clone());
                raw.shell.clone_from(shell);
            }
        }
        raw
    }
}

impl Serialize for Step {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        RawStep::from(self).serialize(out)
    }
}

impl<'de> Deserialize<'de> for Step {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let raw = RawStep::deserialize(de)?;
        Self::try_from(raw).map_err(de::Error::custom)
    }
}

impl JsonSchema for Step {
    fn schema_name() -> Cow<'static, str> {
        "Step".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        RawStep::json_schema(generator)
    }
}

/// Reads a string, number or boolean as text.
struct ScalarVisitor;

impl Visitor<'_> for ScalarVisitor {
    type Value = ScalarText;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a string, number or boolean")
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<ScalarText, E> {
        Ok(ScalarText(text.to_owned()))
    }

    fn visit_bool<E: de::Error>(self, flag: bool) -> Result<ScalarText, E> {
        Ok(ScalarText(flag.to_string()))
    }

    fn visit_i64<E: de::Error>(self, number: i64) -> Result<ScalarText, E> {
        Ok(ScalarText(number.to_string()))
    }

    fn visit_u64<E: de::Error>(self, number: u64) -> Result<ScalarText, E> {
        Ok(ScalarText(number.to_string()))
    }

    fn visit_f64<E: de::Error>(self, number: f64) -> Result<ScalarText, E> {
        Ok(ScalarText(number.to_string()))
    }
}

impl<'de> Deserialize<'de> for ScalarText {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        de.deserialize_any(ScalarVisitor)
    }
}

impl Serialize for ScalarText {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_str(&self.0)
    }
}

impl JsonSchema for ScalarText {
    fn schema_name() -> Cow<'static, str> {
        "Scalar".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "anyOf": [
                {"type": "string"},
                {"type": "number"},
                {"type": "boolean"}
            ]
        })
    }
}

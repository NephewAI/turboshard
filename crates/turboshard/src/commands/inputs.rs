//! The inputs of `plan` and `run`, as the runner sets them.

use std::collections::BTreeMap;
use std::fmt;

use bolero_generator::{TypeGenerator, produce};
use serde::de;
use serde::{Deserialize, Deserializer};
use turboshard_plan::{
    Force, MatrixEntry, Max, ProfileName, RunId, Sample, TaskKey,
    TemplateVariable, VarValue, Vars,
};

use crate::config::config_text;
use crate::environment::{InputValue, JsonInput};

config_text!(
    /// Where the config file is, relative to the workspace.
    ConfigPath
);

/// A flag input: `true` or `false`.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, TypeGenerator,
)]
#[serde(from = "bool")]
pub enum Switch {
    /// `false`.
    #[default]
    Off,
    /// `true`.
    On,
}

/// Keep every nth planned task; 0 keeps all.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, TypeGenerator,
)]
pub struct SampleEvery(#[generator(0..1000u32)] pub u32);

/// `key=value` lines, one variable each.
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct VarLines(
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=3))] pub Vars,
);

/// Task ids separated by white space.
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct TaskIds(
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))] pub Vec<TaskKey>,
);

/// Inputs of `command: plan`. Each doc comment is the input's description in action.yml.
///
/// # Examples
///
/// ```
/// use turboshard::commands::PlanInputs;
/// use turboshard::environment::{InputName, InputValue, Inputs};
///
/// let inputs: Inputs = [("max", "48"), ("vars", "spot=on\nsha=abc")]
///     .into_iter()
///     .map(|(name, value)| (InputName::from(name), InputValue::from(value)))
///     .collect();
/// let plan: PlanInputs = inputs.parse().unwrap();
/// assert_eq!(plan.max.unwrap().0, 48);
/// assert_eq!(plan.vars.0.len(), 2);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TypeGenerator)]
#[serde(rename_all = "kebab-case")]
pub struct PlanInputs {
    /// Path of the YAML config file; the Pkl package renders one
    #[serde(default = "ConfigPath::standard")]
    pub config: ConfigPath,
    /// Key of `profiles` naming the pools this run may use
    #[serde(default = "PlanInputs::default_profile")]
    pub profile: ProfileName,
    /// Replace the config's max for this run, 1-256; empty keeps it
    #[serde(default)]
    pub max: Option<Max>,
    /// Template variables, one key=value per line
    #[serde(default)]
    pub vars: VarLines,
    /// Plan and run every task, past the remote cache
    #[serde(default)]
    pub force: Switch,
    /// Keep every nth planned task, for measurements. 0 keeps all
    #[serde(default)]
    pub sample: SampleEvery,
    /// Run id of an in-flight run whose identical tasks this run leaves out
    #[serde(default)]
    pub defer_to: Option<RunId>,
    /// Also hash with turbo's stock walk, and fail on any difference
    #[serde(default)]
    pub verify: Switch,
    /// Task ids whose placement to explain in the log, space-separated
    #[serde(default)]
    pub explain: TaskIds,
}

/// Inputs of `command: run`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RunInputs {
    /// The shard's matrix entry, as toJSON(matrix)
    pub shard: JsonInput<MatrixEntry>,
}

/// A `vars` line that isn't `key=value`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "line {line} of `vars` is `{text}`, which isn't `key=value`; write one variable per line, as `spot=on`"
)]
pub struct VarsError {
    /// The line, from 1.
    pub line: LineNumber,
    /// What it says.
    pub text: VarValue,
}

/// A line of an input, counted from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineNumber(pub usize);

impl fmt::Display for LineNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl From<bool> for Switch {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

impl From<Switch> for Force {
    fn from(switch: Switch) -> Self {
        match switch {
            Switch::Off => Self::Off,
            Switch::On => Self::On,
        }
    }
}

impl From<SampleEvery> for Sample {
    fn from(every: SampleEvery) -> Self {
        Self(every.0)
    }
}

impl ConfigPath {
    /// Where the config is when the input says nothing.
    #[must_use]
    pub fn standard() -> Self {
        Self::from(".github/turboshard.yml")
    }
}

impl PlanInputs {
    /// The profile when the input says nothing.
    #[must_use]
    pub fn default_profile() -> ProfileName {
        ProfileName::from("default")
    }
}

impl VarLines {
    /// Reads `key=value` lines; blank lines are skipped, and a value may be empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::commands::VarLines;
    /// use turboshard::environment::InputValue;
    ///
    /// let spot = InputValue::from("spot=on\n\nsha=\n");
    /// let vars = VarLines::parse(&spot).unwrap();
    /// assert_eq!(vars.0.len(), 2);
    /// assert!(VarLines::parse(&InputValue::from("spot")).is_err());
    /// ```
    pub fn parse(text: &InputValue) -> Result<Self, VarsError> {
        let mut vars = Vars::new();
        for (index, line) in text.as_ref().lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let (key, value) =
                line.split_once('=').ok_or_else(|| VarsError {
                    line: LineNumber(index.saturating_add(1)),
                    text: VarValue::from(line),
                })?;
            vars.insert(
                TemplateVariable::from(key.trim()),
                VarValue::from(value.trim_end_matches('\r')),
            );
        }
        Ok(Self(vars))
    }
}

impl<'de> Deserialize<'de> for VarLines {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let text = String::deserialize(de)?;
        Self::parse(&InputValue::from(text)).map_err(de::Error::custom)
    }
}

impl<'de> Deserialize<'de> for TaskIds {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let text = String::deserialize(de)?;
        let ids: Result<Vec<TaskKey>, _> =
            text.split_whitespace().map(str::parse).collect();
        ids.map(Self).map_err(de::Error::custom)
    }
}

#[cfg(test)]
mod tests;

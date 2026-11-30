//! What steps leave behind for later steps: env, path, and step results.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use turboshard_plan::EnvVar;

use super::expr::{build_object, show_text};
use crate::exports::SetupExports;
use crate::protocol::EntryName;
use crate::spec::StepId;
use serde_json::Value;

/// Env and path directories, in the order written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct EnvAndPath {
    /// Variables from `GITHUB_ENV`.
    pub(crate) env: BTreeMap<EnvVar, String>,
    /// Directories from `GITHUB_PATH`.
    pub(crate) path: Vec<PathBuf>,
}

impl From<SetupExports> for EnvAndPath {
    fn from(exports: SetupExports) -> Self {
        Self {
            env: exports.env,
            path: exports.path,
        }
    }
}

impl From<EnvAndPath> for SetupExports {
    fn from(effects: EnvAndPath) -> Self {
        Self {
            env: effects.env,
            path: effects.path,
        }
    }
}

/// A capability's effects: what it inherited and what its own steps wrote.
#[derive(Debug, Default)]
pub(crate) struct CapabilityScope {
    /// What the setups it waited for left.
    pub(crate) inherited: EnvAndPath,
    /// What its own steps wrote.
    pub(crate) own: EnvAndPath,
}

/// A scope shared by a setup's steps and its post steps.
pub(crate) type ScopeCell = Arc<Mutex<CapabilityScope>>;

/// How a step ended.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, ::bolero_generator::TypeGenerator,
)]
pub(crate) enum StepOutcome {
    /// It passed.
    Success,
    /// It failed.
    Failure,
    /// Its `if` was false.
    Skipped,
}

/// A step's result, as `steps.<id>` shows it.
#[derive(Debug, Clone, ::bolero_generator::TypeGenerator)]
pub(crate) struct StepRecord {
    /// What it wrote to `GITHUB_OUTPUT`, or the composite's outputs.
    pub(crate) outputs: BTreeMap<EntryName, String>,
    /// How it ended before `continue-on-error`.
    pub(crate) outcome: StepOutcome,
    /// How it ended after.
    pub(crate) conclusion: StepOutcome,
}

/// Step results by id.
pub(crate) type StepMap = BTreeMap<StepId, StepRecord>;

impl EnvAndPath {
    /// Adds what a later writer left over this one's.
    pub(crate) fn overlay_later(&mut self, later: &Self) {
        self.env.extend(later.env.clone());
        self.path.extend(later.path.iter().cloned());
    }
}

impl CapabilityScope {
    /// What a step sees: inherited, then own.
    pub(crate) fn view_as_step(&self) -> EnvAndPath {
        let mut all = self.inherited.clone();
        all.overlay_later(&self.own);
        all
    }
}

impl std::fmt::Display for StepOutcome {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(match self {
            Self::Success => "success",
            Self::Failure => "failure",
            Self::Skipped => "skipped",
        })
    }
}

impl StepRecord {
    /// The record as the `steps.<id>` value.
    fn to_step_value(&self) -> Value {
        let outputs = build_object(
            self.outputs
                .iter()
                .map(|(k, v)| (k.to_string(), show_text(v))),
        );
        build_object([
            ("outputs", outputs),
            ("outcome", show_text(&self.outcome)),
            ("conclusion", show_text(&self.conclusion)),
        ])
    }

    /// The `steps` context for these records.
    pub(crate) fn to_steps_context(steps: &StepMap) -> Value {
        build_object(
            steps
                .iter()
                .map(|(id, step)| (id.0.clone(), step.to_step_value())),
        )
    }
}

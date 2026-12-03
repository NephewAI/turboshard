//! What steps leave behind for later steps: env, path, and step results.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use turboshard_plan::EnvVar;

use crate::protocol::EntryName;
use crate::setup_exports::SetupExports;
use crate::step_id::StepId;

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
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    serde::Serialize,
    ::bolero_generator::TypeGenerator,
)]
#[serde(rename_all = "lowercase")]
pub(crate) enum StepOutcome {
    /// It passed.
    Success,
    /// It failed.
    Failure,
    /// Its `if` was false.
    Skipped,
}

/// A step's result, as `steps.<id>` shows it.
#[derive(Debug, Clone, serde::Serialize, ::bolero_generator::TypeGenerator)]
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

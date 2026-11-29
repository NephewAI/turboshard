//! What steps leave behind for later steps: env, path, and step results.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use turboshard_plan::EnvVar;

use super::expr::{build_object, show_text};
use super::spec::StepId;
use crate::actions::protocol::{EntryName, EntryValue};
use crate::readiness::{EnvValue, Exports};
use serde_json::Value;

/// Env and path directories, in the order written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Effects {
    /// Variables from `GITHUB_ENV`.
    pub(crate) env: BTreeMap<EnvVar, EnvValue>,
    /// Directories from `GITHUB_PATH`.
    pub(crate) path: Vec<PathBuf>,
}

impl From<Exports> for Effects {
    fn from(exports: Exports) -> Self {
        Self {
            env: exports.env,
            path: exports.path,
        }
    }
}

impl From<Effects> for Exports {
    fn from(effects: Effects) -> Self {
        Self {
            env: effects.env,
            path: effects.path,
        }
    }
}

/// A capability's effects: what it inherited and what its own steps wrote.
#[derive(Debug, Default)]
pub(crate) struct Scope {
    /// What the setups it waited for left.
    pub(crate) inherited: Effects,
    /// What its own steps wrote.
    pub(crate) own: Effects,
}

/// A scope shared by a setup's steps and its post steps.
pub(crate) type ScopeCell = Arc<Mutex<Scope>>;

/// How a step ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// It passed.
    Success,
    /// It failed.
    Failure,
    /// Its `if` was false.
    Skipped,
}

/// A step's result, as `steps.<id>` shows it.
#[derive(Debug, Clone)]
pub(crate) struct StepRecord {
    /// What it wrote to `GITHUB_OUTPUT`, or the composite's outputs.
    pub(crate) outputs: BTreeMap<EntryName, EntryValue>,
    /// How it ended before `continue-on-error`.
    pub(crate) outcome: Outcome,
    /// How it ended after.
    pub(crate) conclusion: Outcome,
}

/// Step results by id.
pub(crate) type StepMap = BTreeMap<StepId, StepRecord>;

impl Effects {
    /// Adds what a later writer left over this one's.
    pub(crate) fn layer(&mut self, later: &Self) {
        self.env.extend(later.env.clone());
        self.path.extend(later.path.iter().cloned());
    }
}

impl Scope {
    /// What a step sees: inherited, then own.
    pub(crate) fn view(&self) -> Effects {
        let mut all = self.inherited.clone();
        all.layer(&self.own);
        all
    }
}

impl std::fmt::Display for Outcome {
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
    fn value(&self) -> Value {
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
    pub(crate) fn context(steps: &StepMap) -> Value {
        build_object(
            steps
                .iter()
                .map(|(id, step)| (id.to_string(), step.value())),
        )
    }
}

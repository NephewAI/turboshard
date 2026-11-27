//! What a step wrote to its file commands.

use std::collections::BTreeMap;
use std::str::FromStr;

use turboshard_plan::EnvVar;

use super::super::failure::RunError;
use super::super::scope::Effects;
use crate::actions::protocol::{
    EntryFile, EntryName, EntryValue, Keys, PathFile,
};
use crate::readiness::EnvValue;

/// What a step wrote to its file commands.
#[derive(Debug, Default)]
pub(crate) struct StepEffects {
    /// `GITHUB_OUTPUT`, the last write of each name.
    pub(crate) outputs: BTreeMap<EntryName, EntryValue>,
    /// `GITHUB_ENV` and `GITHUB_PATH`.
    pub(crate) effects: Effects,
    /// `GITHUB_STATE`, the last write of each name.
    pub(crate) state: BTreeMap<EntryName, EntryValue>,
    /// `GITHUB_STEP_SUMMARY`.
    pub(crate) summary: String,
    /// What the process printed.
    pub(crate) printed: String,
}

/// The text of each file a step wrote.
pub(super) struct Texts {
    /// `GITHUB_OUTPUT`.
    pub(super) output: String,
    /// `GITHUB_ENV`.
    pub(super) env: String,
    /// `GITHUB_PATH`.
    pub(super) path: String,
    /// `GITHUB_STATE`.
    pub(super) state: String,
    /// `GITHUB_STEP_SUMMARY`.
    pub(super) summary: String,
    /// What the process printed.
    pub(super) log: String,
}

impl StepEffects {
    /// Reads the file commands the way the runner does.
    pub(super) fn parse(texts: Texts) -> Result<Self, RunError> {
        let env = EntryFile::from_str(&texts.env)?;
        let path = PathFile::from(texts.path.as_str());
        Ok(Self {
            outputs: EntryFile::from_str(&texts.output)?
                .latest(Keys::IgnoreCase),
            effects: Effects {
                env: env
                    .latest(Keys::Exact)
                    .into_iter()
                    .map(|(k, v)| {
                        (
                            EnvVar::from(k.to_string()),
                            EnvValue::from(v.to_string()),
                        )
                    })
                    .collect(),
                path: path.directories().to_vec(),
            },
            state: EntryFile::from_str(&texts.state)?.latest(Keys::IgnoreCase),
            summary: texts.summary,
            printed: texts.log,
        })
    }
}

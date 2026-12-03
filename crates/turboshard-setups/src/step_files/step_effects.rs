//! What a step wrote to its file commands.

use std::collections::BTreeMap;
use std::str::FromStr;

use turboshard_plan::EnvVar;

use super::super::run_error::RunError;
use super::super::setup_exports::SetupExports;
use crate::protocol::{EntryFile, EntryName, NameComparison, PathFile};

/// What a step wrote to its file commands.
#[derive(Debug, Default)]
pub(crate) struct StepEffects {
    /// `GITHUB_OUTPUT`, the last write of each name.
    pub(crate) outputs: BTreeMap<EntryName, String>,
    /// `GITHUB_ENV` and `GITHUB_PATH`.
    pub(crate) exports: SetupExports,
    /// `GITHUB_STATE`, the last write of each name.
    pub(crate) state: BTreeMap<EntryName, String>,
    /// `GITHUB_STEP_SUMMARY`.
    pub(crate) summary: String,
    /// What the process printed.
    pub(crate) printed: String,
}

/// The text of each file a step wrote.
pub(super) struct StepFileTexts {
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
    pub(super) fn from_texts(texts: StepFileTexts) -> Result<Self, RunError> {
        let env = EntryFile::from_str(&texts.env)?;
        let path = PathFile::from(texts.path.as_str());
        Ok(Self {
            outputs: EntryFile::from_str(&texts.output)?
                .latest_values(NameComparison::IgnoreCase),
            exports: SetupExports {
                env: env
                    .latest_values(NameComparison::Exact)
                    .into_iter()
                    .map(|(k, v)| (EnvVar::from(k.to_string()), v.clone()))
                    .collect(),
                path: path.directory_paths().to_vec(),
            },
            state: EntryFile::from_str(&texts.state)?
                .latest_values(NameComparison::IgnoreCase),
            summary: texts.summary,
            printed: texts.log,
        })
    }
}

//! This module holds what a step wrote to its file commands.

use std::collections::BTreeMap;
use std::str::FromStr;

use turboshard_plan::EnvVar;

use crate::SetupError;
use crate::protocol::{EntryFile, EntryName, NameComparison, PathFile};
use crate::running::exports::SetupExports;

/// What a step wrote to its file commands and its log.
#[derive(Debug, Default)]
pub(crate) struct StepEffects {
    /// The `GITHUB_OUTPUT` entries, with the last write of each name.
    pub(crate) outputs: BTreeMap<EntryName, String>,
    /// The `GITHUB_ENV` and `GITHUB_PATH` entries, which later steps inherit.
    pub(crate) exports: SetupExports,
    /// The `GITHUB_STATE` entries, with the last write of each name.
    pub(crate) state: BTreeMap<EntryName, String>,
    /// The `GITHUB_STEP_SUMMARY` text.
    pub(crate) summary: String,
    /// What the process printed to its stdout and stderr.
    pub(crate) printed: String,
}

/// The text of each file that a step wrote.
pub(super) struct StepFileTexts {
    /// The text of the `GITHUB_OUTPUT` file.
    pub(super) output: String,
    /// The text of the `GITHUB_ENV` file.
    pub(super) env: String,
    /// The text of the `GITHUB_PATH` file.
    pub(super) path: String,
    /// The text of the `GITHUB_STATE` file.
    pub(super) state: String,
    /// The text of the `GITHUB_STEP_SUMMARY` file.
    pub(super) summary: String,
    /// What the process printed to its stdout and stderr.
    pub(super) log: String,
}

impl StepEffects {
    /// Reads the file commands the way the runner does.
    pub(super) fn from_texts(texts: StepFileTexts) -> Result<Self, SetupError> {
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
                outputs: BTreeMap::new(),
            },
            state: EntryFile::from_str(&texts.state)?
                .latest_values(NameComparison::IgnoreCase),
            summary: texts.summary,
            printed: texts.log,
        })
    }
}

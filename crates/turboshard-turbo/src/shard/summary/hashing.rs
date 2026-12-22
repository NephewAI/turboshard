//! What a run summary records about how turbo hashed a task.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use serde::Deserialize;
use turboshard_plan::{TaskHashParts, TaskKey};

use super::InputPath;

/// # Summary Task Hashing
///
/// The parts of a summary task that explain its hash: its dependencies, its
/// input files, the components of its hash and its resolved definition.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, TypeGenerator)]
#[serde(rename_all = "camelCase")]
pub struct TaskHashing {
    /// The task's package directory relative to the repository root, empty for
    /// the root package.
    #[serde(default)]
    pub directory: String,
    /// The tasks that this task waits for.
    #[serde(default)]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub dependencies: Vec<TaskKey>,
    /// The hash of each input file that turbo hashed, by path.
    #[serde(default)]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=3))]
    pub inputs: BTreeMap<InputPath, String>,
    /// The components of the task's hash; `None` when turbo recorded none.
    #[serde(default)]
    pub hash_parts: Option<SummaryHashParts>,
    /// The task's resolved definition as compact JSON, or an empty string when
    /// the summary has none.
    #[serde(skip)]
    pub definition: String,
}

impl TaskHashing {
    /// Returns the hashing with the task's resolved definition as compact
    /// JSON, which is empty when the summary has none.
    #[must_use]
    pub fn with_definition(
        self,
        definition: Option<serde_json::Value>,
    ) -> Self {
        let definition = definition.map(|value| value.to_string());
        Self {
            definition: definition.unwrap_or_default(),
            ..self
        }
    }
}

/// # Summary Hash Parts
///
/// The components of a task's hash as turbo's run summary records them, with
/// full hashes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TypeGenerator)]
#[serde(rename_all = "camelCase")]
pub struct SummaryHashParts {
    /// The global hash that the task's package folds in.
    pub global_hash: String,
    /// The global hash without the root's dependencies.
    pub global_inputs_hash: String,
    /// The hash of the package's external dependencies, when it has one.
    pub external_deps_hash: Option<String>,
    /// The hash of the rest of the task's definition.
    pub definition_hash: String,
    /// The hashed environment variables, as `NAME=<sha256 of the value>`.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub env: Vec<String>,
}

impl SummaryHashParts {
    /// # Shorten Summary Parts
    ///
    /// Returns the parts in the form that the plan stores, so the two compare.
    #[must_use]
    pub fn to_plan_parts(&self) -> TaskHashParts {
        TaskHashParts::from_full_hashes(
            &self.global_hash,
            &self.global_inputs_hash,
            self.external_deps_hash.as_deref(),
            &self.definition_hash,
            self.env.iter().map(String::as_str),
        )
    }
}

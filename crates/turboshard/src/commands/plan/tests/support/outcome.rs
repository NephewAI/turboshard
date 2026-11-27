//! What a plan wrote: outputs, summary, log and plan.json.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use turboshard_plan::{Matrices, MatrixEntry};

use super::Failure;
use crate::actions::protocol::{EntryName, EntryValue};

/// What a plan wrote.
#[derive(Debug)]
pub(in crate::commands::plan::tests) struct Outcome {
    /// The outputs, last write of each.
    pub(in crate::commands::plan::tests) outputs:
        BTreeMap<EntryName, EntryValue>,
    /// The step summary.
    pub(in crate::commands::plan::tests) summary: String,
    /// The log lines the command wrote itself.
    pub(in crate::commands::plan::tests) log: String,
    /// `.turboshard/plan.json`.
    pub(in crate::commands::plan::tests) file: Value,
}

impl Outcome {
    /// An output's text.
    pub(in crate::commands::plan::tests) fn output(
        &self,
        name: &'static str,
    ) -> Result<&str, Failure> {
        let value = self.outputs.get(&EntryName::from(name));
        value.map(AsRef::as_ref).ok_or(Failure::Missing(name))
    }

    /// Whether an output was set.
    pub(in crate::commands::plan::tests) fn has(&self, name: &str) -> bool {
        self.outputs.contains_key(&EntryName::from(name))
    }

    /// A matrices output.
    pub(in crate::commands::plan::tests) fn matrices(
        &self,
        name: &'static str,
    ) -> Result<Matrices, Failure> {
        Ok(serde_json::from_str(self.output(name)?)?)
    }

    /// Every entry of the `matrices` output.
    pub(in crate::commands::plan::tests) fn entries(
        &self,
    ) -> Result<Vec<MatrixEntry>, Failure> {
        Ok(self.matrices("matrices")?.into_values().flatten().collect())
    }

    /// The task ids a matrices output lists.
    pub(in crate::commands::plan::tests) fn listed(
        &self,
        name: &'static str,
    ) -> Result<BTreeSet<String>, Failure> {
        let matrices = self.matrices(name)?;
        let entries = matrices.values().flatten();
        let tasks = entries.flat_map(|entry| entry.tasks.keys());
        Ok(tasks.map(ToString::to_string).collect())
    }
}

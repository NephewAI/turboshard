//! What a plan wrote: outputs, summary, log and plan.json.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use turboshard_plan::{GroupMatrices, JobGroup, MatrixEntry};

use super::Failure;
use turboshard_setups::protocol::EntryName;

/// What a plan wrote.
#[derive(Debug)]
pub(crate) struct PlanOutcome {
    /// The outputs, last write of each.
    pub(crate) outputs: BTreeMap<EntryName, String>,
    /// The step summary.
    pub(crate) summary: String,
    /// The log lines the command wrote itself.
    pub(crate) log: String,
    /// The plan.json the cache stored.
    pub(crate) file: Value,
}

impl PlanOutcome {
    /// An output's text.
    pub(crate) fn output_text(
        &self,
        name: &'static str,
    ) -> Result<&str, Failure> {
        let value = self.outputs.get(name);
        value
            .map(AsRef::as_ref)
            .ok_or_else(|| Failure::msg(format!("missing {name}")))
    }

    /// The seconds plan.json says `group` is planned for.
    pub(crate) fn planned_seconds_of(&self, group: &JobGroup) -> u64 {
        let at = format!("/groups/{group}/planned_seconds");
        let seconds = self.file.pointer(&at);
        seconds.and_then(Value::as_u64).unwrap_or(0)
    }

    /// Whether the summary has `group`'s row, for `shards` shards in `box`.
    pub(crate) fn has_summary_row(
        &self,
        group: &JobGroup,
        shards: usize,
    ) -> bool {
        let planned = self.planned_seconds_of(group);
        let pools = format!("box ×{shards}");
        let row = format!("| {group} | {shards} | {pools} | {planned} |");
        self.summary.contains(&row)
    }

    /// Whether an output was set.
    pub(crate) fn has_output(&self, name: &str) -> bool {
        self.outputs.contains_key(name)
    }

    /// A matrices output.
    pub(crate) fn read_matrices(
        &self,
        name: &'static str,
    ) -> Result<GroupMatrices, Failure> {
        Ok(serde_json::from_str(self.output_text(name)?)?)
    }

    /// Every entry of the `matrices` output.
    pub(crate) fn read_entries(&self) -> Result<Vec<MatrixEntry>, Failure> {
        Ok(self
            .read_matrices("matrices")?
            .into_values()
            .flatten()
            .collect())
    }

    /// The task ids a matrices output lists.
    pub(crate) fn list_task_ids(
        &self,
        name: &'static str,
    ) -> Result<BTreeSet<String>, Failure> {
        let matrices = self.read_matrices(name)?;
        let entries = matrices.values().flatten();
        let tasks = entries.flat_map(|entry| entry.tasks.iter());
        Ok(tasks.map(|task| task.id.to_string()).collect())
    }
}

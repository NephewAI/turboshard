//! What a plan wrote: outputs, summary, log and `plan.json`.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use turboshard_plan::{GroupMatrices, MatrixEntry};
use turboshard_setups::protocol::EntryName;

/// What a plan wrote to the runner and the cache.
#[derive(Debug)]
pub(crate) struct PlanOutcome {
    pub(crate) id: usize,
    pub(crate) outputs: BTreeMap<EntryName, String>,
    pub(crate) summary: String,
    pub(crate) log: String,
    /// What the plan logged through tracing, one line for each event.
    pub(crate) phases: String,
    /// The `plan.json` that the cache stored.
    pub(crate) file: Value,
}

impl PlanOutcome {
    pub(crate) fn output(&self, name: &str) -> &str {
        self.outputs.get(name).expect("the output is set")
    }

    /// Gives the sorted ids of a list in `plan.json`, whose items are ids or
    /// objects with an `id`.
    fn file_ids(&self, list: &str) -> Vec<String> {
        let items = self.file.get(list).and_then(Value::as_array);
        let mut ids: Vec<String> = items
            .into_iter()
            .flatten()
            .filter_map(|item| item.get("id").or(Some(item))?.as_str())
            .map(|id| self.without_case(id))
            .collect();
        ids.sort();
        ids
    }

    /// Gives the ids of the planned tasks.
    pub(crate) fn planned_ids(&self) -> Vec<String> {
        self.file_ids("tasks")
    }

    /// Gives the ids that `defer-to` left out.
    pub(crate) fn deferred_ids(&self) -> Vec<String> {
        self.file_ids("deferred")
    }

    /// Reads a matrices output.
    pub(crate) fn matrices(&self, name: &str) -> GroupMatrices {
        serde_json::from_str(self.output(name)).expect("matrices")
    }

    /// Reads the full entries of the plan's own shards from the stored plan.
    pub(crate) fn entries(&self) -> Vec<MatrixEntry> {
        self.stored_entries("shards")
    }

    /// Reads the full entries of one list of the stored plan.
    pub(crate) fn stored_entries(&self, list: &str) -> Vec<MatrixEntry> {
        let items = self.file.get(list).cloned().unwrap_or_default();
        serde_json::from_value(items).expect("stored entries")
    }

    /// Gives the sorted task ids that the stored plan lists for the matrices
    /// output of this name, `matrices` or `left`.
    pub(crate) fn matrix_ids(&self, name: &str) -> Vec<String> {
        let list = if name == "left" { "left" } else { "shards" };
        let entries = self.stored_entries(list);
        let tasks = entries.iter().flat_map(|e| e.tasks.iter());
        let mut ids: Vec<_> = tasks
            .map(|t| self.without_case(&t.id.to_string()))
            .collect();
        ids.sort();
        ids
    }

    /// Tells whether every task weighs what `earlier` stored for its hash in
    /// `run`.
    pub(crate) fn is_weighed_from(&self, earlier: &Self, run: u64) -> bool {
        let tasks = self.file.get("tasks").and_then(Value::as_array);
        let weighed = |task: &Value| {
            let id = task.get("id")?.as_str()?;
            let old = earlier.file.pointer(&format!("/hashes/{id}"))?;
            let weight = task.get("weight")?;
            Some(
                weight.get("source") == Some(&json!("cache"))
                    && weight.get("hash") == Some(old)
                    && weight.get("run") == Some(&json!(run)),
            )
        };
        let tasks: Vec<_> = tasks.into_iter().flatten().collect();
        !tasks.is_empty()
            && tasks.iter().all(|task| weighed(task) == Some(true))
    }

    fn without_case(&self, text: &str) -> String {
        text.replace(&format!("c{}-", self.id), "")
    }

    /// Renders the outputs and the summary as text for a snapshot, without the
    /// task hashes, which differ from case to case.
    pub(crate) fn render(&self) -> String {
        let mut outputs: Vec<(String, Value)> = self
            .outputs
            .iter()
            .map(|(name, text)| {
                let value = serde_json::from_str(text).expect("json outputs");
                (name.to_string(), value)
            })
            .collect();
        for (_, value) in &mut outputs {
            drop_hashes(value);
        }
        let outputs = serde_json::to_string_pretty(&outputs).expect("json");
        self.without_case(&format!("{outputs}\n---\n{}", self.summary))
    }
}

/// Removes every `hash` and `parts` field, which hold hashes, from `value`.
fn drop_hashes(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            fields.remove("hash");
            fields.remove("parts");
            fields.values_mut().for_each(drop_hashes);
        }
        Value::Array(items) => items.iter_mut().for_each(drop_hashes),
        _ => {}
    }
}

//! Reading plan.json.

use std::collections::BTreeSet;

use serde_json::Value;

use super::Outcome;

impl Outcome {
    /// The ids of the tasks plan.json says were planned.
    pub(crate) fn planned(&self) -> BTreeSet<String> {
        self.collect_ids("tasks", true)
    }

    /// The ids plan.json says `defer-to` left out.
    pub(crate) fn deferred(&self) -> BTreeSet<String> {
        self.collect_ids("deferred", false)
    }

    /// Ids in a list of plan.json: its strings, or its objects' `id`.
    fn collect_ids(&self, list: &str, objects: bool) -> BTreeSet<String> {
        let items = self.file.get(list).and_then(Value::as_array);
        let items = items.into_iter().flatten();
        let id = |item: &Value| {
            let at = if objects { item.get("id") } else { Some(item) };
            at.and_then(Value::as_str).map(str::to_owned)
        };
        items.filter_map(id).collect()
    }

    /// The plan with its timings removed, for comparing two plans.
    pub(crate) fn without_timings(&self) -> Value {
        let mut file = self.file.clone();
        if let Some(map) = file.as_object_mut() {
            map.remove("timings_ms");
        }
        file
    }

    /// Whether every task weighs what `earlier` stored for its hash in `run`.
    pub(crate) fn weighed_from(&self, earlier: &Self, run: u64) -> bool {
        let tasks = self.file.get("tasks").and_then(Value::as_array);
        let weighed = |task: &Value| {
            let id = task.get("id")?.as_str()?;
            let old = earlier.file.pointer(&format!("/hashes/{id}"))?;
            let weight = task.get("weight")?;
            let seen = (weight.get("source"), weight.get("hash"));
            let held = (Some(&Value::from("cache")), Some(old));
            Some(seen == held && weight.get("run") == Some(&Value::from(run)))
        };
        let mut tasks = tasks.into_iter().flatten().peekable();
        tasks.peek().is_some() && tasks.all(|task| weighed(task) == Some(true))
    }
}

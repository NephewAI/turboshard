//! Reading plan.json.

use std::collections::BTreeSet;

use serde_json::Value;

use super::Json;
use super::Outcome;

impl Outcome {
    /// The ids of the tasks plan.json says were planned.
    pub(in crate::commands::plan::tests) fn planned(&self) -> BTreeSet<String> {
        self.collect_ids("tasks", true)
    }

    /// The ids plan.json says `defer-to` left out.
    pub(in crate::commands::plan::tests) fn deferred(
        &self,
    ) -> BTreeSet<String> {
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
    pub(in crate::commands::plan::tests) fn without_timings(&self) -> Value {
        let mut file = self.file.clone();
        if let Some(map) = file.as_object_mut() {
            map.remove("timings_ms");
        }
        file
    }

    /// Whether every task weighs what `earlier` stored for its hash in `run`.
    pub(in crate::commands::plan::tests) fn weighed_from(
        &self,
        earlier: &Self,
        run: u64,
    ) -> bool {
        let tasks = self.file.get("tasks").and_then(Value::as_array);
        let weighed = |task: &Value| {
            let id = Json::text(task, &["id"])?;
            let old = Json::at(&earlier.file, &["hashes", id])?;
            let weight = task.get("weight")?;
            Some(
                Json::text(weight, &["source"]) == Some("cache")
                    && weight.get("hash") == Some(old)
                    && weight.get("run") == Some(&Value::from(run)),
            )
        };
        let mut tasks = tasks.into_iter().flatten().peekable();
        tasks.peek().is_some() && tasks.all(|task| weighed(task) == Some(true))
    }
}

//! Builds the JSON a case serves from GitHub's examples.

use serde_json::Value;

use super::{RUNNERS_FOR_REPO, WORKFLOW_RUNS};

/// Builds the JSON a case serves from GitHub's examples.
pub(crate) struct Example;

impl Example {
    /// An example parsed as JSON.
    pub(crate) fn json(text: &str) -> Value {
        serde_json::from_str(text).unwrap_or(Value::Null)
    }

    /// The first element of an example's array under `key`.
    pub(crate) fn first(text: &str, key: &str) -> Value {
        Self::json(text)
            .get(key)
            .and_then(|items| items.get(0))
            .cloned()
            .unwrap_or(Value::Null)
    }

    /// `value` with each of `fields` set.
    pub(crate) fn with<const N: usize>(
        mut value: Value,
        fields: [(&str, Value); N],
    ) -> Value {
        if let Some(object) = value.as_object_mut() {
            let set = fields.into_iter();
            object.extend(set.map(|(key, field)| (key.to_owned(), field)));
        }
        value
    }

    /// A runner like the example's, with its own id and name.
    pub(crate) fn runner(number: usize, name: &str) -> Value {
        let runner = Self::first(RUNNERS_FOR_REPO, "runners");
        Self::with(
            runner,
            [("id", Value::from(number)), ("name", Value::from(name))],
        )
    }

    /// A list answer holding `items` under `key` out of `total`.
    pub(crate) fn list(key: &str, items: &[Value], total: usize) -> String {
        serde_json::json!({ "total_count": total, key: items }).to_string()
    }
}

impl Example {
    /// `run` as one whose code came from the repository `full_name`.
    pub(crate) fn headed_by(mut run: Value, full_name: &str) -> Value {
        let head = run
            .get_mut("head_repository")
            .and_then(Value::as_object_mut);
        if let Some(head) = head {
            head.insert("full_name".to_owned(), Value::from(full_name));
        }
        run
    }

    /// The example's first workflow run, numbered `id`, from `full_name`.
    pub(crate) fn run(id: u64, full_name: &str) -> Value {
        let run = Self::first(WORKFLOW_RUNS, "workflow_runs");
        let run = Self::with(run, [("id", Value::from(id))]);
        Self::headed_by(run, full_name)
    }
}

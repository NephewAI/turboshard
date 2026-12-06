//! Builds the JSON a case serves from GitHub's examples.

use serde_json::Value;

use turboshard_plan::RunnerState;

use super::{RUNNERS, WORKFLOW_RUNS};

/// An example parsed as JSON.
pub(crate) fn parse_example_json(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or(Value::Null)
}

/// The first element of an example's array under `key`.
pub(crate) fn take_first_example(text: &str, key: &str) -> Value {
    parse_example_json(text)
        .get(key)
        .and_then(|items| items.get(0))
        .cloned()
        .unwrap_or(Value::Null)
}

/// `value` with each of `fields` set.
pub(crate) fn set_example_fields<const N: usize>(
    mut value: Value,
    fields: [(&str, Value); N],
) -> Value {
    if let Some(object) = value.as_object_mut() {
        let set = fields.into_iter();
        object.extend(set.map(|(key, field)| (key.to_owned(), field)));
    }
    value
}

/// A runner like the example's, with its own id and name, which is its one label.
pub(crate) fn make_runner_example(number: usize, name: &str) -> Value {
    let runner = take_first_example(RUNNERS, "runners");
    let labels =
        serde_json::json!([{ "id": number, "name": name, "type": "custom" }]);
    set_example_fields(
        runner,
        [
            ("id", Value::from(number)),
            ("name", Value::from(name)),
            ("labels", labels),
        ],
    )
}

/// The labels of `runners`, in order.
pub(crate) fn list_labels(runners: Vec<RunnerState>) -> Vec<String> {
    let labels = runners.into_iter().flat_map(|runner| runner.labels);
    labels.map(|label| label.to_string()).collect()
}

/// A list answer holding `items` under `key` out of `total`.
pub(crate) fn make_list_answer(
    key: &str,
    items: &[Value],
    total: usize,
) -> String {
    serde_json::json!({ "total_count": total, key: items }).to_string()
}

/// `run` as one whose code came from the repository `full_name`.
pub(crate) fn set_head_repository(mut run: Value, full_name: &str) -> Value {
    let head = run
        .get_mut("head_repository")
        .and_then(Value::as_object_mut);
    if let Some(head) = head {
        head.insert("full_name".to_owned(), Value::from(full_name));
    }
    run
}

/// The example's first workflow run, numbered `id`, from `full_name`.
pub(crate) fn make_run_example(id: u64, full_name: &str) -> Value {
    let run = take_first_example(WORKFLOW_RUNS, "workflow_runs");
    let run = set_example_fields(run, [("id", Value::from(id))]);
    set_head_repository(run, full_name)
}

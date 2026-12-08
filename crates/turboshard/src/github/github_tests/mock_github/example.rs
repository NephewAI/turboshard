//! The builders of the JSON that a case serves, derived from GitHub's
//! documented examples.

use serde_json::Value;

use super::{RUNNERS, WORKFLOW_RUNS};

/// Parses an example's text as JSON.
pub(crate) fn parse_example_json(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or(Value::Null)
}

/// Returns the first element of the example's array under `key`.
pub(crate) fn take_first_example(text: &str, key: &str) -> Value {
    parse_example_json(text)
        .get(key)
        .and_then(|items| items.get(0))
        .cloned()
        .unwrap_or(Value::Null)
}

/// Returns `value` with each of `fields` set.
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

/// Builds a runner like the example's, whose name is also its one label.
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

/// Builds a list answer that holds `items` under `key` out of `total` items.
pub(crate) fn make_list_answer(
    key: &str,
    items: &[Value],
    total: usize,
) -> String {
    serde_json::json!({ "total_count": total, key: items }).to_string()
}

/// Returns `run` changed to have come from the repository `full_name`.
pub(crate) fn set_head_repository(mut run: Value, full_name: &str) -> Value {
    let head = run
        .get_mut("head_repository")
        .and_then(Value::as_object_mut);
    if let Some(head) = head {
        head.insert("full_name".to_owned(), Value::from(full_name));
    }
    run
}

/// Builds the example's first workflow run, numbered `id`, from the repository
/// `full_name`.
pub(crate) fn make_run_example(id: u64, full_name: &str) -> Value {
    let run = take_first_example(WORKFLOW_RUNS, "workflow_runs");
    let run = set_example_fields(run, [("id", Value::from(id))]);
    set_head_repository(run, full_name)
}

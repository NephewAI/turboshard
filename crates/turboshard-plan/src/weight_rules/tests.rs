//! Properties of the config's weights.

use bolero::check;

use super::*;
use crate::names::{PackageName, TaskName};
use crate::task_tag::TaskTag;

#[test]
fn a_fallback_rule_loads_exactly_when_it_has_one_matcher() {
    check!()
        .with_type::<(
            Option<TaskKey>,
            Option<TaskName>,
            Option<PackageName>,
            Option<TaskTag>,
        )>()
        .for_each(|(id, task, package, tag)| {
            let matchers = [
                id.as_ref().map(|id| ("id", id.to_string())),
                task.as_ref().map(|task| ("task", task.to_string())),
                package
                    .as_ref()
                    .map(|package| ("package", package.to_string())),
                tag.as_ref().map(|tag| ("tag", tag.to_string())),
            ];
            let written: Vec<(&str, String)> =
                matchers.into_iter().flatten().collect();
            let seconds = std::iter::once(("seconds".to_owned(), 5.into()));
            let named = written
                .iter()
                .map(|(key, value)| ((*key).to_owned(), value.clone().into()));
            let rule: serde_json::Map<String, serde_json::Value> =
                seconds.chain(named).collect();
            let loaded = serde_json::from_value::<FallbackRule>(rule.into());
            assert_eq!(loaded.is_ok(), written.len() == 1);
            if let (Err(error), 2..) = (loaded, written.len()) {
                assert!(error.to_string().contains("unknown field"));
            }
        });
}

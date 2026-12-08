//! Property tests for the config's weights.

use bolero::check;

use super::*;
use crate::names::{PackageName, TaskName};
use crate::tasks::tag::TaskTag;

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

#[test]
fn a_fallback_rule_weighs_a_task_when_its_matcher_picks_the_id_or_a_tag() {
    check!()
        .with_type::<(TaskKey, TurboTask, TaskKey, TaskTag)>()
        .for_each(|(id, task, other, tag)| {
            let rule = |matcher| FallbackRule {
                matcher,
                seconds: Duration::ZERO,
                strays: NoStrays,
            };
            let own = [
                RuleMatcher::Id(id.clone()),
                RuleMatcher::Package(id.package.clone()),
            ]
            .into_iter()
            .chain(task.all_tags().cloned().map(RuleMatcher::Tag));
            own.for_each(|matcher| {
                assert!(rule(matcher).matches_task(id, task));
            });
            let others = [
                (RuleMatcher::Id(other.clone()), other == id),
                (
                    RuleMatcher::Tag(tag.clone()),
                    task.all_tags().any(|t| t == tag),
                ),
            ];
            let others = others.into_iter();
            others.for_each(|(matcher, picks)| {
                assert_eq!(rule(matcher).matches_task(id, task), picks);
            });
        });
}

//! Properties of the config's weights.

use bolero::check;

use super::*;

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
            if let (Err(error), false) = (loaded, written.is_empty()) {
                assert!(error.to_string().contains(&written.len().to_string()));
            }
        });
}

#[test]
fn weights_serialize_back_to_themselves() {
    check!().with_type::<WeightRules>().for_each(|weights| {
        let json = serde_json::to_string(weights).unwrap_or_default();
        assert_eq!(
            serde_json::from_str::<WeightRules>(&json).ok().as_ref(),
            Some(weights)
        );
    });
}

#[test]
fn a_rule_matches_the_tasks_its_matcher_names() {
    check!()
        .with_type::<(FallbackRule, TaskKey, TurboTask)>()
        .for_each(|(rule, id, task)| {
            let expected = match &rule.matcher {
                RuleMatcher::Id(own) => own == id,
                RuleMatcher::Task(name) => *name == id.task,
                RuleMatcher::Package(package) => *package == id.package,
                RuleMatcher::Tag(tag) => {
                    task.tags.contains(tag) || task.package_tags.contains(tag)
                }
            };
            assert_eq!(rule.matches_task(id, task), expected);
        });
}

#[test]
fn an_unknown_key_in_weights_fails_to_load() {
    check!().with_type::<WeightRules>().for_each(|weights| {
        let mut json = serde_json::to_value(weights).unwrap_or_default();
        if let Some(object) = json.as_object_mut() {
            object.insert("extra".to_owned(), 1.into());
        }
        assert!(serde_json::from_value::<WeightRules>(json).is_err());
    });
}

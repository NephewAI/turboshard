//! Properties of the tag rules.

use std::collections::BTreeSet;

use bolero::check;

use super::*;

#[test]
fn a_task_gets_the_tags_of_every_rule_that_picks_it() {
    check!()
        .with_type::<(TagRules, TaskKey, TurboTask)>()
        .for_each(|(rules, id, task)| {
            let task = TurboTask {
                deps: Vec::new(),
                ..task.clone()
            };
            let held: BTreeSet<&TaskTag> = task.all_tags().collect();
            let granted = rules
                .0
                .iter()
                .filter(|rule| rule.matcher.matches_tags(id, task.all_tags()))
                .flat_map(|rule| rule.add.iter());
            let expected: BTreeSet<&TaskTag> =
                held.iter().copied().chain(granted).collect();
            let tagged = rules.tag_tasks(
                TaskList::new(vec![(id.clone(), task.clone())])
                    .unwrap_or_default(),
            );
            let got = tagged.iter().flat_map(|(_, task)| task.all_tags());
            assert_eq!(got.collect::<BTreeSet<_>>(), expected);
            let kept = tagged.iter().map(|(_, task)| &task.package_tags);
            assert!(kept.eq([&task.package_tags]));
        });
}

#[test]
fn rules_serialize_back_to_themselves_and_reject_an_unknown_key() {
    check!().with_type::<TagRule>().for_each(|rule| {
        let json = serde_json::to_value(rule).unwrap_or_default();
        let back = serde_json::from_value::<TagRule>(json.clone());
        assert_eq!(back.ok().as_ref(), Some(rule));
        let mut extra = json;
        if let Some(object) = extra.as_object_mut() {
            object.insert("extra".to_owned(), 1.into());
        }
        assert!(serde_json::from_value::<TagRule>(extra).is_err());
    });
}

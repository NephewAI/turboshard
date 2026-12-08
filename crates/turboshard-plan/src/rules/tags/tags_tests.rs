//! Property tests for the tag rules.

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

//! Property tests for what a matcher picks.

use bolero::check;

use super::*;

#[test]
fn a_matcher_picks_a_task_exactly_when_the_field_it_names_agrees() {
    check!()
        .with_type::<(TaskKey, Vec<TaskTag>, TaskKey, TaskTag)>()
        .for_each(|(id, tags, other, tag)| {
            let own = [
                RuleMatcher::Id(id.clone()),
                RuleMatcher::Task(id.task.clone()),
                RuleMatcher::Package(id.package.clone()),
            ]
            .into_iter()
            .chain(tags.iter().cloned().map(RuleMatcher::Tag));
            own.for_each(|matcher| {
                assert!(matcher.matches_tags(id, tags.iter()));
            });
            let others = [
                (RuleMatcher::Id(other.clone()), other == id),
                (RuleMatcher::Task(other.task.clone()), other.task == id.task),
                (
                    RuleMatcher::Package(other.package.clone()),
                    other.package == id.package,
                ),
                (RuleMatcher::Tag(tag.clone()), tags.contains(tag)),
            ];
            let others = others.into_iter();
            others.for_each(|(matcher, picks)| {
                assert_eq!(matcher.matches_tags(id, tags.iter()), picks);
            });
        });
}

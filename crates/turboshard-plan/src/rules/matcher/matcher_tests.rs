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

/// Returns whether a `Task` matcher with this pattern picks a task of this
/// name.
fn task_pattern_picks(pattern: &str, task: &str) -> bool {
    let id = TaskKey {
        package: PackageName::from("p"),
        task: TaskName::from(task),
    };
    RuleMatcher::Task(TaskName::from(pattern))
        .matches_tags(&id, std::iter::empty())
}

#[test]
fn a_task_pattern_with_one_star_picks_names_by_prefix_and_suffix() {
    check!()
        .with_type::<(TaskName, TaskName, TaskName)>()
        .for_each(|(head, middle, tail)| {
            let pattern = format!("{head}*{tail}");
            assert!(task_pattern_picks(&pattern, &format!("{head}{tail}")));
            assert!(task_pattern_picks(
                &pattern,
                &format!("{head}{middle}{tail}")
            ));
            assert!(!task_pattern_picks(
                &pattern,
                &format!("{head}{middle}{tail}x")
            ));
            assert!(!task_pattern_picks(
                &pattern,
                &format!("x{head}{middle}{tail}")
            ));
            assert!(task_pattern_picks("*", &middle.0));
        });
}

#[test]
fn a_task_pattern_with_several_stars_needs_its_parts_in_order() {
    check!()
        .with_generator(0..PATTERN_CASES.len())
        .exhaustive()
        .for_each(|index| {
            let (task, picked) = PATTERN_CASES[*index];
            assert_eq!(task_pattern_picks("a*b*c", task), picked, "{task}");
        });
}

/// Task names and whether the pattern `a*b*c` picks each.
const PATTERN_CASES: [(&str, bool); 7] = [
    ("abc", true),
    ("a1b2c", true),
    ("abbc", true),
    ("acb", false),
    ("ab", false),
    ("abcx", false),
    ("xabc", false),
];

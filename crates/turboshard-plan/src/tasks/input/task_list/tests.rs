//! Property tests for the validated task list.

use bolero::check;
use bolero_generator::produce;

use super::*;

#[test]
fn a_task_list_is_accepted_exactly_when_it_ascends_and_its_deps_are_others() {
    check!()
        .with_generator(
            produce::<Vec<(TaskKey, TurboTask)>>()
                .with()
                .len(0usize..=4),
        )
        .for_each(|tasks| {
            let pairs = tasks.iter().zip(tasks.iter().skip(1));
            let ascends =
                pairs.clone().all(|(before, after)| before.0 < after.0);
            let others = tasks.iter().enumerate().all(|(at, (_, task))| {
                task.deps
                    .iter()
                    .all(|dep| dep.0 != at && dep.0 < tasks.len())
            });
            let list = TaskList::new(tasks.clone());
            assert_eq!(list.is_ok(), ascends && others);
            let named = list.as_ref().err().map(ToString::to_string);
            assert!(named.is_none_or(|text| !text.is_empty()));
        });
}

#[test]
fn a_generated_task_list_holds_what_new_accepts_and_finds_each_key() {
    check!().with_type::<TaskList>().for_each(|list| {
        let again = TaskList::new(list.to_vec());
        assert_eq!(again.as_ref(), Ok(list));
        assert_eq!(list.into_iter().count(), list.len());
        let found = list
            .into_iter()
            .all(|(key, task)| list.find_task(key) == Some(task));
        assert!(found);
    });
}

#[test]
fn ranging_a_map_keeps_every_task_and_yields_a_valid_list() {
    check!()
        .with_generator(
            produce::<BTreeMap<TaskKey, TurboTask>>()
                .with()
                .len(0usize..=6),
        )
        .for_each(|map| {
            let ranged = list_in_range(map.clone());
            assert_eq!(ranged.len(), map.len());
            assert!(TaskList::new(ranged).is_ok());
        });
}

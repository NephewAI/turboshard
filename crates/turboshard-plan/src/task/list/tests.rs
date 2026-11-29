//! Properties of the validated task list.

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
        let found = list
            .into_iter()
            .all(|(key, task)| list.find_task(key) == Some(task));
        assert!(found);
    });
}

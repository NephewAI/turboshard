//! Two walks that hash differently.

use bolero::check;
use turboshard_plan::{TaskHash, TaskList};

use crate::graph::{
    GraphError, GraphWalk, LoadOptions, PackageManagerCheck, TaskGraph,
};
use crate::settings::TurboSettings;

#[test]
fn graphs_agree_until_hashes_differ_and_name_at_most_five() {
    check!()
        .with_type::<(TaskGraph, u8)>()
        .for_each(|(graph, flips)| {
            let mut flipped = graph.tasks.to_vec();
            let count = flipped
                .iter_mut()
                .take(usize::from(*flips))
                .map(|(_, task)| {
                    let hash = task
                        .hash
                        .as_ref()
                        .map_or(String::new(), ToString::to_string);
                    task.hash = Some(TaskHash::from(format!("{hash}!")));
                })
                .count();
            let tasks = TaskList::new(flipped).unwrap_or_default();
            let said =
                graph.agree_with(&TaskGraph { tasks }).err().map(|error| {
                    match error {
                        GraphError::WalksDisagree { first, total } => {
                            (first.0.len(), usize::try_from(total.0).ok())
                        }
                        _ => (usize::MAX, None),
                    }
                });
            let expected = (count > 0).then_some((count.min(5), Some(count)));
            assert_eq!(said, expected);
        });
}

#[test]
fn the_other_walk_is_the_one_not_asked_for() {
    check!().with_type::<GraphWalk>().for_each(|walk| {
        let options = LoadOptions {
            tasks: Vec::new(),
            walk: *walk,
            affected_base: None,
            settings: TurboSettings::default(),
            package_manager: PackageManagerCheck::Required,
        };
        assert_ne!(options.with_other_walk().walk, *walk);
    });
}

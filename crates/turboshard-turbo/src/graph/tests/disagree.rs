//! Two walks that hash differently.

use bolero::check;
use turboshard_plan::{TaskHash, TaskList};

use crate::graph::{GraphError, TaskGraph};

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
            let outcome = graph.agree_with(&TaskGraph { tasks });
            match (count, outcome) {
                (0, Ok(())) => {}
                (
                    total,
                    Err(GraphError::WalksDisagree { first, total: said }),
                ) => {
                    assert_eq!(usize::try_from(said.0), Ok(total));
                    assert_eq!(first.0.len(), total.min(5));
                }
                (_, other) => assert!(other.is_ok(), "{other:?}"),
            }
        });
}

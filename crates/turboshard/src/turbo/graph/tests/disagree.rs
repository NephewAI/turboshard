//! Two walks that hash differently.

use bolero::check;
use turboshard_plan::TaskHash;

use crate::turbo::graph::{Graph, GraphError};

#[test]
fn graphs_agree_until_hashes_differ_and_name_at_most_five() {
    check!()
        .with_type::<(Graph, u8)>()
        .for_each(|(graph, flips)| {
            let mut other = graph.clone();
            let flipped = other.tasks.values_mut().take(usize::from(*flips));
            let count = flipped
                .map(|task| {
                    let hash = task
                        .hash
                        .as_ref()
                        .map_or(String::new(), ToString::to_string);
                    task.hash = Some(TaskHash::from(format!("{hash}!")));
                })
                .count();
            let outcome = graph.agree_with(&other);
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

//! Properties of the task graph.

use std::collections::BTreeSet;

use bolero::check;

use super::*;

#[test]
fn a_node_has_the_sorted_positions_of_the_dependencies_the_graph_holds() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let graph = TaskGraph::build_graph(request);
        let ids: Vec<&TaskKey> = request.tasks.keys().collect();
        assert_eq!(graph.nodes.len(), ids.len());
        graph.nodes.iter().enumerate().for_each(|(at, node)| {
            let held: BTreeSet<usize> = node
                .task
                .deps
                .iter()
                .filter_map(|dep| ids.iter().position(|id| *id == dep))
                .filter(|dep| *dep != at)
                .collect();
            assert_eq!(node.deps, held.into_iter().collect::<Vec<_>>());
            assert_eq!(
                graph.is_scripted(at),
                node.task.script == ScriptPresence::Present
            );
        });
        assert!(!graph.is_scripted(ids.len()));
    });
}

#[test]
fn reach_is_every_missed_task_a_chain_of_missed_dependencies_leads_to() {
    check!()
        .with_type::<(PlanRequest, u8)>()
        .for_each(|(request, start)| {
            let graph = TaskGraph::build_graph(request);
            let start = usize::from(*start).checked_rem(graph.nodes.len());
            let start = start.unwrap_or(0);
            let mut want = BTreeSet::new();
            let mut stack = vec![start];
            while let Some(at) = stack.pop() {
                let deps = graph.nodes.get(at).map(|n| n.deps.clone());
                deps.unwrap_or_default().into_iter().for_each(|dep| {
                    let missed = graph.nodes.get(dep).is_some_and(|n| n.missed);
                    if missed && want.insert(dep) {
                        stack.push(dep);
                    }
                });
            }
            want.remove(&start);
            assert_eq!(graph.missed_prerequisites(start), &want);
        });
}

#[test]
fn a_task_has_to_run_unless_the_cache_has_it_and_the_run_is_not_forced() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let graph = TaskGraph::build_graph(request);
        graph.nodes.iter().for_each(|node| {
            let answer = node.task.hash.as_ref().map(|h| request.cache.get(h));
            let hit = node.task.cacheable == CachePolicy::Cached
                && answer == Some(Some(&CacheState::Hit));
            assert_eq!(node.missed, !hit || request.force == CacheForce::On);
        });
    });
}

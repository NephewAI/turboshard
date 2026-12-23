//! Properties of when a pool starts its batch and of what the pools never do,
//! whatever order members join and tasks fail in.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::task::Context;

use bolero::check;
use bolero_generator::{TypeGenerator, produce};
use tokio::sync::oneshot;
use turboshard_plan::{BatchDefinition, TaskKey};

use super::decision::{PoolCounts, PoolRelease};
use super::dependents::TaskDependents;
use super::{BatchMember, BatchPools};

/// The tasks of the pool properties: four `lint` members, two `style`
/// members and a task that is no member.
const TASKS: [&str; 7] = [
    "p0#lint", "p1#lint", "p2#lint", "p3#lint", "q0#style", "q1#style",
    "x#build",
];

/// How many of `TASKS` are members.
const MEMBERS: usize = 6;

/// The cap of every batch in the pool properties.
const CAP: usize = 3;

/// Something that happens to the pools.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum PoolEvent {
    /// The member at the index joins its pool.
    Join(#[generator(produce::<u8>().with().bounds(0..6))] u8),
    /// The task at the index fails.
    Fail(#[generator(produce::<u8>().with().bounds(0..7))] u8),
    /// The engine asks for releases with this many free slots.
    Release(#[generator(produce::<u8>().with().bounds(0..3))] u8),
}

/// Makes the key of the task at `at` in `TASKS`.
fn key_task(at: u8) -> TaskKey {
    TASKS
        .get(usize::from(at))
        .copied()
        .unwrap_or("x#build")
        .parse()
        .unwrap()
}

/// Makes pools of the six members with a cap of `CAP`, where `x#build` blocks
/// `p1#lint` and `p0#lint` blocks `p3#lint`.
fn open_pools() -> BatchPools {
    let definition: BatchDefinition =
        serde_json::from_value(serde_json::json!({
            "run": "tool {dirs}",
            "format": "checkstyle",
            "max-members": CAP,
        }))
        .unwrap();
    let definition = Arc::new(definition);
    let members: BTreeMap<TaskKey, BatchMember> = (0..MEMBERS)
        .map(|at| {
            let member = BatchMember {
                definition: definition.clone(),
                dir: format!("packages/{at}"),
            };
            (key_task(u8::try_from(at).unwrap()), member)
        })
        .collect();
    let edges = [(6, 1), (0, 3)]
        .into_iter()
        .map(|(dep, dependent)| (key_task(dep), key_task(dependent)));
    BatchPools::new(&members, TaskDependents::from_edges(edges))
}

/// What a property run did to the pools.
struct PoolRun {
    /// The pools.
    pools: Arc<BatchPools>,
    /// What resolves when each joined member's batch starts.
    waits: BTreeMap<TaskKey, oneshot::Receiver<()>>,
}

impl PoolRun {
    /// Applies `events` to fresh pools.
    fn apply_events(events: &[PoolEvent]) -> Self {
        let mut run = Self {
            pools: Arc::new(open_pools()),
            waits: BTreeMap::new(),
        };
        for event in events {
            match *event {
                PoolEvent::Join(at) => run.join_once(at),
                PoolEvent::Fail(at) => run.pools.note_failed(&key_task(at)),
                PoolEvent::Release(idle) => {
                    run.release_due(usize::from(idle));
                }
            }
        }
        run
    }

    /// Polls the pools with `idle` free slots and tells whether any batch
    /// started.
    fn release_due(&self, idle: usize) -> bool {
        let mut cx = Context::from_waker(futures::task::noop_waker_ref());
        self.pools.poll_held(idle, &|_| true, &mut cx).is_ready()
    }

    /// Makes the task at `at` join its pool unless it already did.
    fn join_once(&mut self, at: u8) {
        let task = key_task(at);
        if !self.waits.contains_key(&task) {
            let wait = self.pools.join_pool(&task, f64::from(at));
            self.waits.extend(wait.map(|wait| (task, wait)));
        }
    }

    /// Lists the joined members whose batch started.
    fn list_released(&mut self) -> Vec<TaskKey> {
        self.waits
            .iter_mut()
            .filter_map(|(task, wait)| {
                wait.try_recv().is_ok().then(|| task.clone())
            })
            .collect()
    }
}

#[test]
fn an_empty_pool_holds() {
    check!().with_type::<PoolCounts>().for_each(|counts| {
        let empty = PoolCounts {
            waiting: 0,
            ..*counts
        };
        assert_eq!(empty.decide_release(), None);
    });
}

#[test]
fn a_pool_that_reached_the_cap_starts_whatever_else_holds() {
    check!().with_type::<PoolCounts>().for_each(|counts| {
        let room = counts.count_batch_room();
        let full = PoolCounts {
            waiting: u16::try_from(room).unwrap(),
            ..*counts
        };
        assert_eq!(full.decide_release(), Some(PoolRelease::Full));
    });
}

#[test]
fn a_pool_waits_only_for_members_that_may_come_while_no_slot_idles() {
    check!().with_type::<PoolCounts>().for_each(|counts| {
        let room = counts.count_batch_room();
        let partial = usize::from(counts.waiting) < room;
        match (counts.waiting, counts.decide_release()) {
            (0, release) => assert_eq!(release, None),
            (_, Some(PoolRelease::Full)) => assert!(!partial),
            (_, Some(PoolRelease::Exhausted)) => {
                assert!(partial && counts.coming == 0);
            }
            (_, Some(PoolRelease::Idle)) => {
                assert!(partial && counts.coming > 0 && counts.idle_slots > 0);
            }
            (_, None) => {
                assert!(partial && counts.coming > 0 && counts.idle_slots == 0);
            }
        }
    });
}

#[test]
fn a_batch_never_holds_more_members_than_the_cap() {
    check!().with_type::<Vec<PoolEvent>>().for_each(|events| {
        let mut run = PoolRun::apply_events(events);
        let mut released = run.list_released();
        while let Some(picked) = released.pop() {
            let mates = run.pools.take_batch_mates(&picked, &released);
            assert!(mates.len() < CAP, "{events:?}");
            let batch = std::iter::once(&picked)
                .chain(mates.iter().filter_map(|at| released.get(*at)));
            assert!(batch.clone().all(|task| task.task == picked.task));
            let taken: Vec<TaskKey> = batch.skip(1).cloned().collect();
            released.retain(|task| !taken.contains(task));
        }
    });
}

#[test]
fn a_free_slot_drains_every_pool_that_joined() {
    check!().with_type::<Vec<PoolEvent>>().for_each(|events| {
        let mut run = PoolRun::apply_events(events);
        while run.release_due(1) {}
        let released = run.list_released();
        assert_eq!(released.len(), run.waits.len(), "{events:?}");
    });
}

#[test]
fn a_refused_batch_keeps_waiting() {
    check!().with_type::<Vec<PoolEvent>>().for_each(|events| {
        let mut run = PoolRun::apply_events(events);
        let before = run.list_released().len();
        let mut cx = Context::from_waker(futures::task::noop_waker_ref());
        let polled = run.pools.poll_held(1, &|_| false, &mut cx);
        assert!(polled.is_pending());
        while run.release_due(1) {}
        let after = run.list_released().len();
        assert_eq!(before.saturating_add(after), run.waits.len());
    });
}

#[test]
fn members_that_wait_on_a_failed_task_leave_the_pool_to_the_others() {
    check!()
        .with_type::<bool>()
        .exhaustive()
        .for_each(|reversed| {
            let mut run = PoolRun::apply_events(&[PoolEvent::Fail(6)]);
            let order = if *reversed { [2, 0] } else { [0, 2] };
            for at in order {
                run.join_once(at);
            }
            assert!(run.release_due(0));
            assert_eq!(run.list_released().len(), 2);
        });
}

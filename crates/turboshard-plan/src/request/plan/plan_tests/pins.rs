//! Property tests for pins, hosts and caps over two pools of one group.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::*;

/// Which of the two pools a task is pinned to, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum Pin {
    /// The task is pinned to no pool.
    Free,
    /// The task is pinned to pool `p`.
    ToFirst,
    /// The task is pinned to pool `q`.
    ToSecond,
}

/// A task's pin and whether it needs the `linux` host.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct TaskWish {
    /// The pool that the task is pinned to.
    pin: Pin,
    /// Whether the task needs a host.
    hosted: bool,
}

impl TaskWish {
    /// Returns the tags that the wish asks for.
    fn asked_tags(self) -> Vec<TaskTag> {
        let pin = match self.pin {
            Pin::Free => None,
            Pin::ToFirst => Some(PoolName::from("p")),
            Pin::ToSecond => Some(PoolName::from("q")),
        };
        let host = self.hosted.then(|| CapName::from("linux"));
        let pin = pin.map(TaskTag::Pool).into_iter();
        pin.chain(host.map(TaskTag::Needs)).collect()
    }

    /// Returns whether the pool at `at`, hosting or not, suits the wish.
    fn suits_pool(self, at: usize, hosting: bool) -> bool {
        let pinned = match self.pin {
            Pin::Free => true,
            Pin::ToFirst => at == 0,
            Pin::ToSecond => at == 1,
        };
        pinned && (hosting || !self.hosted)
    }
}

/// Two tasks with wishes, two pools that host or not, and a cap or none.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct PinCase {
    /// The wish of each task.
    wishes: [TaskWish; 2],
    /// Whether each pool has the host.
    hosting: [bool; 2],
    /// Whether the run is capped at one runner.
    capped: bool,
}

impl PinCase {
    /// Returns the task keys, in order.
    fn task_keys() -> [TaskKey; 2] {
        ["x", "y"].map(|name| TaskKey::from_str_parts(name, "t"))
    }

    /// Returns the pools that suit each task.
    fn suited_pools(self) -> Vec<Vec<usize>> {
        let hosting = self.hosting.iter().enumerate();
        let suits = |wish: &TaskWish| {
            let fits =
                hosting.clone().filter(|(at, h)| wish.suits_pool(*at, **h));
            fits.map(|(at, _)| at).collect()
        };
        self.wishes.iter().map(suits).collect()
    }
}

impl From<PinCase> for PlanRequest {
    /// Builds the request that the case describes.
    fn from(case: PinCase) -> Self {
        let pool = |at: usize, name: &str| RunnerPool {
            name: PoolName::from(name),
            has: (case.hosting.get(at) == Some(&true))
                .then(|| CapName::from("linux"))
                .into_iter()
                .collect(),
            ..RunnerPool::plain_pool()
        };
        let tasks = PinCase::task_keys().into_iter().zip(case.wishes);
        let tasks = tasks.map(|(key, wish)| {
            let task = TurboTask::plain_task(Vec::new(), ListingStatus::Listed);
            (
                key,
                TurboTask {
                    tags: wish.asked_tags(),
                    ..task
                },
            )
        });
        Self {
            tasks: TaskList::new(tasks.collect()).unwrap_or_default(),
            pools: vec![pool(0, "p"), pool(1, "q")],
            max: case.capped.then_some(MaxRunners::MIN),
            ..PlanRequest::default()
        }
    }
}

#[test]
fn a_task_lands_on_a_pool_that_suits_its_pin_and_host_and_a_cap_holds() {
    check!()
        .with_type::<PinCase>()
        .exhaustive()
        .for_each(|case| {
            let options = case.suited_pools();
            let stranded = options.iter().any(Vec::is_empty);
            let result = PlanRequest::from(*case).plan_shards();
            let said = result.as_ref().err().map(ToString::to_string);
            let stuck =
                said.is_some_and(|said| said.contains("no eligible pool"));
            assert!(!stranded || stuck);
            assert!(stranded || case.capped || result.is_ok());
            let Ok(plan) = result else {
                return;
            };
            let limit = if case.capped { 1 } else { 256 };
            let groups = plan.groups.values();
            assert!(groups.into_iter().all(|g| g.shards.0 <= limit));
            let landed =
                PinCase::task_keys().iter().zip(options).all(|(key, own)| {
                    let shard =
                        plan.shards.iter().find(|s| s.planned.contains(key));
                    shard.is_some_and(|shard| own.contains(&shard.pool))
                });
            assert!(landed);
        });
}

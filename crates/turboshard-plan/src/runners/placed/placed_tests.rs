//! Property tests for how runners are placed on full and free fleets.

use std::time::Duration;

use bolero::{TypeGenerator, check, produce};

use super::*;
use crate::names::PoolName;
use crate::runners::fleet::FreeRunners;
use crate::runners::max::MaxRunners;
use crate::runners::pool::OnFull;
use crate::shards::count::ShardCount;

/// One class with a few fixed pools, each with an `on-full` and free runners.
#[derive(Debug, TypeGenerator)]
struct FleetScene {
    #[generator(produce::<Vec<_>>().with().len(1usize..=4))]
    pools: Vec<(OnFull, FreeRunners)>,
    #[generator(1usize..=12)]
    units: usize,
    count: MaxRunners,
}

/// What a scene placed: the free and queued runners of each pool.
struct Placement {
    free: Vec<usize>,
    queued: Vec<usize>,
    wanted: usize,
    notes: Vec<PlanNote>,
}

impl FleetScene {
    fn request(&self) -> PlanRequest {
        let mut request = PlanRequest::sharing_a_prerequisite(
            Duration::from_secs(60),
            Duration::ZERO,
        );
        request.shards = ShardCount::Fixed(self.count);
        request.max = None;
        request.pools = self
            .pools
            .iter()
            .enumerate()
            .map(|(at, (on_full, free))| {
                let mut pool = RunnerPool::plain_pool();
                pool.name = PoolName::from(format!("p{at}").as_str());
                pool.fleet = FleetKind::Fixed;
                pool.on_full = *on_full;
                request.free.insert(pool.name.clone(), *free);
                pool
            })
            .collect();
        request
    }

    fn place(&self) -> Result<Placement, PlanError> {
        let class = RoutingClass {
            group: JobGroup::from("g"),
            units: (0..self.units).collect(),
            pools: (0..self.pools.len()).collect(),
            duration: Duration::from_secs(60),
        };
        let placed = PlacedRunners::place_runners(&[class], &self.request())?;
        let given = placed.runners.first().cloned().unwrap_or_default();
        let free: Vec<usize> =
            self.pools.iter().map(|(_, n)| usize::from(n.0)).collect();
        let queued = free.iter().enumerate().map(|(at, free)| {
            let used = given.iter().filter(|pool| **pool == at).count();
            used.saturating_sub(*free)
        });
        Ok(Placement {
            queued: queued.collect(),
            free,
            wanted: usize::from(u16::from(self.count)).min(self.units),
            notes: placed.notes,
        })
    }

    fn first_queues(&self) -> bool {
        let first = self.pools.first();
        first.is_some_and(|(on_full, _)| *on_full == OnFull::Queue)
    }
}

#[test]
fn free_runners_go_first_and_only_the_rest_queue() {
    check!().with_type::<FleetScene>().for_each(|scene| {
        let Ok(placed) = scene.place() else { return };
        let room: usize = placed.free.iter().sum();
        let queued: usize = placed.queued.iter().sum();
        let expected = placed.wanted.saturating_sub(room);
        assert_eq!(queued, if scene.first_queues() { expected } else { 0 });
    });
}

#[test]
fn only_queueing_pools_take_queued_runners_each_in_turn_with_a_note() {
    check!().with_type::<FleetScene>().for_each(|scene| {
        let Ok(placed) = scene.place() else { return };
        let queueing: Vec<usize> = scene
            .pools
            .iter()
            .enumerate()
            .filter(|(_, (on_full, _))| *on_full == OnFull::Queue)
            .map(|(at, _)| at)
            .collect();
        let shares: Vec<usize> = queueing
            .iter()
            .filter_map(|at| placed.queued.get(*at).copied())
            .collect();
        assert_eq!(
            placed.queued.iter().sum::<usize>(),
            shares.iter().sum::<usize>()
        );
        assert!(shares.windows(2).all(|pair| pair[0] >= pair[1]));
        let most = shares.iter().max().copied().unwrap_or(0);
        let least = shares.iter().min().copied().unwrap_or(0);
        assert!(most <= least.saturating_add(1));
        let waiting = placed.queued.iter().filter(|n| **n > 0).count();
        assert_eq!(placed.notes.len(), waiting);
    });
}

#[test]
fn a_class_whose_best_pool_fails_errors_only_when_nothing_is_free() {
    check!().with_type::<FleetScene>().for_each(|scene| {
        let nothing_free = scene.pools.iter().all(|(_, free)| free.0 == 0);
        let failed = scene.place().is_err();
        assert_eq!(failed, nothing_free && !scene.first_queues());
    });
}

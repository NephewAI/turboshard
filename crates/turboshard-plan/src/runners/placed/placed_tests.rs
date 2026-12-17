//! Property tests for how runners are placed on full and free fleets.

use std::collections::BTreeSet;
use std::time::Duration;

use bolero::{TypeGenerator, check, produce};

use super::*;
use crate::names::PoolName;
use crate::runners::fleet::FreeRunners;
use crate::runners::max::MaxRunners;
use crate::runners::pool::OnFull;
use crate::shards::count::ShardCount;

/// A few free runners, so that a scene often queues.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct ScarceRunners(#[generator(0..3u16)] u16);

/// One class with a few fixed pools, each with an `on-full` and free runners.
#[derive(Debug, TypeGenerator)]
struct FleetScene {
    #[generator(produce::<Vec<_>>().with().len(1usize..=4))]
    pools: Vec<(OnFull, ScarceRunners)>,
    #[generator(1usize..=12)]
    units: usize,
    count: MaxRunners,
    offline: [bool; 4],
}

/// Which pools of a scene have no runner online.
#[derive(Clone, Copy)]
enum Offline {
    /// None.
    No,
    /// The ones the scene marks.
    Marked,
    /// Every pool that queues.
    EveryQueueing,
}

/// What a scene placed: the free and queued runners of each pool.
struct Placement {
    given: Vec<usize>,
    free: Vec<usize>,
    queued: Vec<usize>,
    wanted: usize,
    notes: Vec<PlanNote>,
}

impl FleetScene {
    fn offline_pools(&self, offline: Offline) -> BTreeSet<PoolName> {
        let pools = self.pools.iter().enumerate();
        let offline_at = |at: usize, on_full: OnFull| match offline {
            Offline::No => false,
            Offline::Marked => self.offline.get(at).copied().unwrap_or(false),
            Offline::EveryQueueing => on_full == OnFull::Queue,
        };
        pools
            .filter(|(at, (on_full, _))| offline_at(*at, *on_full))
            .map(|(at, _)| PoolName::from(format!("p{at}").as_str()))
            .collect()
    }

    fn request(&self, offline: Offline) -> PlanRequest {
        let mut request = PlanRequest::sharing_a_prerequisite(
            Duration::from_secs(60),
            Duration::ZERO,
        );
        request.shards = ShardCount::Fixed(self.count);
        request.max = None;
        request.offline = self.offline_pools(offline);
        request.pools = self
            .pools
            .iter()
            .enumerate()
            .map(|(at, (on_full, free))| {
                let mut pool = RunnerPool::plain_pool();
                pool.name = PoolName::from(format!("p{at}").as_str());
                pool.fleet = FleetKind::Fixed;
                pool.on_full = *on_full;
                request.free.insert(pool.name.clone(), FreeRunners(free.0));
                pool
            })
            .collect();
        request
    }

    fn place(&self) -> Result<Placement, PlanError> {
        self.place_with(Offline::No)
    }

    fn place_with(&self, offline: Offline) -> Result<Placement, PlanError> {
        let class = RoutingClass {
            group: JobGroup::from("g"),
            units: (0..self.units).collect(),
            pools: (0..self.pools.len()).collect(),
            duration: Duration::from_secs(60),
        };
        let placed =
            PlacedRunners::place_runners(&[class], &self.request(offline))?;
        let given = placed.runners.first().cloned().unwrap_or_default();
        let free: Vec<usize> =
            self.pools.iter().map(|(_, n)| usize::from(n.0)).collect();
        let queued = free.iter().enumerate().map(|(at, free)| {
            let used = given.iter().filter(|pool| **pool == at).count();
            used.saturating_sub(*free)
        });
        Ok(Placement {
            given: given.clone(),
            queued: queued.collect(),
            free,
            wanted: usize::from(u16::from(self.count)).min(self.units),
            notes: placed.notes,
        })
    }

    fn queueing_at(&self) -> Vec<usize> {
        let pools = self.pools.iter().enumerate();
        let queues =
            pools.filter(|(_, (on_full, _))| *on_full == OnFull::Queue);
        queues.map(|(at, _)| at).collect()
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

#[test]
fn no_shard_queues_on_an_offline_pool_while_an_online_one_queues() {
    check!().with_type::<FleetScene>().for_each(|scene| {
        let Ok(placed) = scene.place_with(Offline::Marked) else {
            return;
        };
        let offline = scene.offline_pools(Offline::Marked);
        let is_down = |at: &usize| {
            offline.contains(&PoolName::from(format!("p{at}").as_str()))
        };
        let queueing = scene.queueing_at();
        let down: Vec<usize> =
            queueing.iter().copied().filter(is_down).collect();
        if down.len() == queueing.len() {
            return;
        }
        for at in &down {
            assert_eq!(placed.queued.get(*at), Some(&0));
        }
        let skipped = placed
            .notes
            .iter()
            .filter(|note| matches!(note, PlanNote::OfflineSkipped { .. }))
            .count();
        let queued: usize = placed.queued.iter().sum();
        assert_eq!(skipped, if queued > 0 { down.len() } else { 0 });
    });
}

#[test]
fn a_class_with_every_queueing_pool_offline_queues_on_its_best_one_with_a_note()
{
    check!().with_type::<FleetScene>().for_each(|scene| {
        let Ok(placed) = scene.place_with(Offline::EveryQueueing) else {
            return;
        };
        let queued: usize = placed.queued.iter().sum();
        if queued == 0 {
            return;
        }
        let best = scene
            .pools
            .iter()
            .position(|(on_full, _)| *on_full == OnFull::Queue);
        let on_best = best.and_then(|at| placed.queued.get(at)).copied();
        assert_eq!(on_best, Some(queued));
        let named = placed.notes.iter().find_map(|note| match note {
            PlanNote::OfflineQueued { pools, .. } => Some(pools.len()),
            _ => None,
        });
        let queueing = scene
            .pools
            .iter()
            .filter(|(on_full, _)| *on_full == OnFull::Queue)
            .count();
        assert_eq!(named, Some(queueing));
    });
}

#[test]
fn offline_pools_change_nothing_when_free_runners_cover_the_class() {
    check!().with_type::<FleetScene>().for_each(|scene| {
        let (Ok(plain), Ok(marked)) =
            (scene.place(), scene.place_with(Offline::Marked))
        else {
            return;
        };
        if plain.queued.iter().sum::<usize>() == 0 {
            assert_eq!(plain.given, marked.given);
            assert!(marked.notes.is_empty());
        }
    });
}

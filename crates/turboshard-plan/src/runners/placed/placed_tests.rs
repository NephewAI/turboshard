//! Property tests for how runners are placed on full and free fleets.

use std::time::Duration;

use bolero::{TypeGenerator, check, produce};

use super::*;
use crate::names::PoolName;
use crate::runners::fleet::FreeRunners;
use crate::runners::max::MaxRunners;
use crate::runners::pool::OnFull;
use crate::runners::profile::TimeFactor;
use crate::shards::count::ShardCount;

/// A fixed pool with few free runners, so that a scene often queues.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct SceneFleet {
    on_full: OnFull,
    #[generator(0..3u16)]
    free: u16,
    #[generator(1..12usize)]
    online: usize,
    #[generator(0..12usize)]
    queued: usize,
    factor: TimeFactor,
}

/// One class with a few fixed pools.
#[derive(Debug, TypeGenerator)]
struct FleetScene {
    #[generator(produce::<Vec<_>>().with().len(1usize..=4))]
    pools: Vec<SceneFleet>,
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
    fn has_offline(&self, at: usize, offline: Offline) -> bool {
        match offline {
            Offline::No => false,
            Offline::Marked => self.offline[at],
            Offline::EveryQueueing => self.pools[at].on_full == OnFull::Queue,
        }
    }

    fn count_fleet(&self, at: usize, offline: Offline) -> FleetCensus {
        let (fleet, down) = (&self.pools[at], self.has_offline(at, offline));
        FleetCensus {
            listed: Some(fleet.online),
            online: if down { 0 } else { fleet.online },
            queued: Some(fleet.queued),
            ..FleetCensus::with_free(FreeRunners(fleet.free))
        }
    }

    fn request(&self, offline: Offline) -> PlanRequest {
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
            .map(|(at, fleet)| {
                let mut pool = RunnerPool::plain_pool();
                pool.name = PoolName::from(format!("p{at}").as_str());
                pool.fleet = FleetKind::Fixed;
                pool.on_full = fleet.on_full;
                pool.shard.time_factor = fleet.factor;
                let census = self.count_fleet(at, offline);
                request.fleets.insert(pool.name.clone(), census);
                pool
            })
            .collect();
        request
    }

    fn place(&self) -> Result<Placement, PlanError> {
        self.place_with(Offline::No)
    }

    fn place_with(&self, offline: Offline) -> Result<Placement, PlanError> {
        self.place_classes(1, offline)
    }

    /// Places this many equal classes, each with the scene's units and pools.
    fn place_classes(
        &self,
        classes: usize,
        offline: Offline,
    ) -> Result<Placement, PlanError> {
        let class = RoutingClass {
            group: JobGroup::from("g"),
            units: (0..self.units).collect(),
            pools: (0..self.pools.len()).collect(),
            duration: Duration::from_secs(60),
            longest: Duration::from_secs(60),
            ram_time: Duration::ZERO,
        };
        let placed = PlacedRunners::place_runners(
            &vec![class; classes],
            &self.request(offline),
        )?;
        let given = placed.runners.concat();
        let free: Vec<usize> =
            self.pools.iter().map(|n| usize::from(n.free)).collect();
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
        let queues = pools.filter(|(_, pool)| pool.on_full == OnFull::Queue);
        queues.map(|(at, _)| at).collect()
    }

    fn first_queues(&self) -> bool {
        let first = self.pools.first();
        first.is_some_and(|pool| pool.on_full == OnFull::Queue)
    }

    /// Computes how long the last of `ours` queued jobs of this run waits.
    fn wait_behind(&self, at: usize, ours: usize) -> f64 {
        let fleet = &self.pools[at];
        let jobs = u32::try_from(fleet.queued.saturating_add(ours)).unwrap();
        let runners = u32::try_from(fleet.online).unwrap();
        f64::from(jobs) / f64::from(runners) * f64::from(fleet.factor)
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
fn only_queueing_pools_take_queued_runners_each_with_a_note() {
    check!().with_type::<FleetScene>().for_each(|scene| {
        let Ok(placed) = scene.place() else { return };
        let queueing = scene.queueing_at();
        let on_queueing: usize =
            queueing.iter().map(|at| placed.queued[*at]).sum();
        assert_eq!(placed.queued.iter().sum::<usize>(), on_queueing);
        let waiting = placed.queued.iter().filter(|n| **n > 0).count();
        assert_eq!(placed.notes.len(), waiting);
    });
}

#[test]
fn no_queued_runner_would_start_sooner_on_another_queueing_pool() {
    let scenes = produce::<(FleetScene, bool)>();
    check!()
        .with_generator(scenes)
        .for_each(|(scene, two_classes)| {
            let classes = usize::from(*two_classes).saturating_add(1);
            let Ok(placed) = scene.place_classes(classes, Offline::No) else {
                return;
            };
            let queueing = scene.queueing_at();
            for at in queueing.iter().filter(|at| placed.queued[**at] > 0) {
                let wait = scene.wait_behind(*at, placed.queued[*at]);
                for other in queueing.iter().filter(|other| *other != at) {
                    let more = placed.queued[*other].saturating_add(1);
                    let there = scene.wait_behind(*other, more);
                    let is_better = if other < at {
                        wait < there
                    } else {
                        wait <= there
                    };
                    assert!(is_better, "{wait} on {at}, {there} on {other}");
                }
            }
        });
}

#[test]
fn a_class_whose_best_pool_fails_errors_only_when_nothing_is_free() {
    check!().with_type::<FleetScene>().for_each(|scene| {
        let nothing_free = scene.pools.iter().all(|pool| pool.free == 0);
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
        let is_down = |at: &usize| scene.has_offline(*at, Offline::Marked);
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
        let queueing = scene.queueing_at();
        assert_eq!(placed.queued[queueing[0]], queued);
        let named = placed.notes.iter().find_map(|note| match note {
            PlanNote::OfflineQueued { pools, .. } => Some(pools.len()),
            _ => None,
        });
        assert_eq!(named, Some(queueing.len()));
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

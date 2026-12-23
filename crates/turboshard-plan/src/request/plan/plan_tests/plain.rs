//! Property tests for requests that can always be planned, and their matrices.

use std::time::Duration;

use bolero::check;

use super::*;
use crate::runners::capabilities::CapabilityKind;
use crate::shards::context::RunAttempt;
use crate::shards::matrix::{
    GroupMatrices, MatrixEntry, PlanLocation, PlanStep, PlanStore,
};

/// Where a plan job of attempt `attempt` stored its plan, in the remote cache.
fn locate(attempt: u32) -> PlanLocation {
    PlanLocation {
        attempt: RunAttempt(attempt),
        step: PlanStep {
            job: "plan".to_owned(),
            action: "__run".to_owned(),
        },
        store: PlanStore::Turbo,
    }
}

#[test]
fn a_plannable_request_plans_and_its_plan_lists_hashes_pools_and_runners() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = request.clone().into_plannable();
        let plan = request.plan_shards();
        assert!(plan.is_ok(), "{:?}", plan.err());
        let Ok(plan) = plan else { return };
        assert_eq!(plan.placed_ids().len(), plan.tasks.len());
        assert_eq!(plan.shards.is_empty(), plan.tasks.is_empty());
        let hashed = request
            .tasks
            .iter()
            .filter_map(|(id, task)| Some((id.clone(), task.hash.clone()?)));
        assert_eq!(plan.hashes, hashed.collect());
        assert_eq!(plan.pools.len(), request.pools.len());
        plan.pools
            .iter()
            .zip(&request.pools)
            .for_each(|(used, pool)| {
                let shards = plan
                    .shards
                    .iter()
                    .filter(|s| s.entry.pool == pool.name)
                    .count();
                assert_eq!(used.name, pool.name);
                assert_eq!(used.free, None);
                assert_eq!(used.shards, RunnerCount::from(shards));
            });
    });
}

#[test]
fn every_shard_runs_the_before_tasks_setup_unless_its_pool_has_it() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let mut request = request.clone().into_plannable();
        let before = CapName::from("before-everything");
        let setup = CapabilityKind::Setup(Duration::from_secs(5));
        request.capabilities.defined.insert(before.clone(), setup);
        request.capabilities.before_tasks.insert(before.clone());
        let Ok(plan) = request.plan_shards() else {
            return;
        };
        plan.shards.iter().for_each(|shard| {
            let pool = &request.pools[shard.pool];
            let runs = CapFlag::from(!pool.has.contains(&before));
            assert_eq!(shard.entry.needs.get(&before), Some(&runs));
        });
    });
}

#[test]
fn a_fixed_fleet_reports_its_free_runners() {
    check!().with_type::<(PlanRequest, FreeRunners)>().for_each(
        |(request, free)| {
            let mut request = request.clone().into_plannable();
            request.pools.iter_mut().for_each(|pool| {
                pool.fleet = FleetKind::Fixed;
                pool.on_full = OnFull::Queue;
                let census = FleetCensus::with_free(*free);
                request.fleets.insert(pool.name.clone(), census);
            });
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            plan.pools.iter().for_each(|used| {
                assert_eq!(used.free, Some(*free));
            });
        },
    );
}

#[test]
fn every_group_gets_a_matrix_of_its_shards_and_the_left_ones_of_the_rescue() {
    check!().with_type::<(PlanRequest, Vec<bool>)>().for_each(
        |(request, picks)| {
            let req = request.without_defer().into_plannable();
            let Ok(old) = req.plan_shards() else { return };
            let (next, _) = req.with_deferral(&old, picks);
            let Ok(plan) = next.plan_shards() else { return };
            let (at, none) = (locate(1), OutputBytes(0));
            let routed = plan.route_outputs(&at, LeftOutput::Written, none);
            let Ok(RoutedOutputs {
                matrices,
                left: Some(left),
            }) = routed
            else {
                return;
            };
            let groups = plan.groups.len();
            assert_eq!((matrices.len(), left.len()), (groups, groups));
            plan.groups.keys().for_each(|group| {
                let named = JobGroup(format!("left-{group}"));
                let rescue =
                    plan.left.iter().filter(|s| s.entry.group == *group);
                let own = plan.group_shards(group).len();
                assert_eq!(matrices.get(group).map(Vec::len), Some(own));
                assert_eq!(
                    left.get(&named).map(Vec::len),
                    Some(rescue.count())
                );
            });
        },
    );
}

/// Returns the size of the outputs the way the planner counts it.
fn measure_routed(routed: &RoutedOutputs) -> OutputBytes {
    let size = |(name, matrices): (&str, &GroupMatrices)| {
        let json = serde_json::to_string(matrices).unwrap();
        OutputBytes::from_output(name, &json)
    };
    let left = routed.left.iter().map(|left| ("left", left));
    let all = [("matrices", &routed.matrices)].into_iter().chain(left);
    all.map(size).sum()
}

#[test]
fn the_outputs_fit_exactly_up_to_their_budget() {
    check!()
        .with_type::<(PlanRequest, u16)>()
        .for_each(|(request, others)| {
            let request = request.clone().into_plannable();
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let attempt = locate(1);
            let others = OutputBytes(usize::from(*others));
            let wide = OutputBytes(usize::MAX);
            let routed = plan
                .check_outputs(&attempt, LeftOutput::Written, others, wide)
                .unwrap();
            let size: OutputBytes =
                [measure_routed(&routed), others].into_iter().sum();
            let under = OutputBytes(size.0.saturating_sub(1));
            let at = |budget: OutputBytes| {
                plan.check_outputs(
                    &attempt,
                    LeftOutput::Written,
                    others,
                    budget,
                )
            };
            assert_eq!(at(size).as_ref(), Ok(&routed));
            let limit = under;
            assert_eq!(at(under), Err(OutputsError::TooLarge { size, limit }));
        });
}

#[test]
fn a_routed_shard_ignores_the_tasks_and_what_they_carry() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = request.clone().into_plannable();
        let Ok(plan) = request.plan_shards() else {
            return;
        };
        let mut bare = plan.clone();
        let entries = bare.shards.iter_mut().chain(bare.left.iter_mut());
        entries.for_each(|shard| {
            shard.entry.tasks.clear();
            shard.entry.env.clear();
            shard.entry.sparse.clear();
        });
        let route = |plan: &ShardPlan| {
            let (attempt, none) = (locate(3), OutputBytes(0));
            plan.route_outputs(&attempt, LeftOutput::Written, none)
        };
        assert_eq!(route(&plan), route(&bare));
    });
}

#[test]
fn every_routed_shard_stands_for_exactly_one_entry_of_the_plan() {
    let generated = check!().with_type::<(PlanRequest, PlanLocation)>();
    generated.for_each(|(request, at)| {
        let Ok(plan) = request.clone().into_plannable().plan_shards() else {
            return;
        };
        let routed = plan
            .route_outputs(at, LeftOutput::Written, OutputBytes(0))
            .unwrap();
        let lists = [
            (Some(&routed.matrices), &plan.shards),
            (routed.left.as_ref(), &plan.left),
        ];
        for (matrices, shards) in lists {
            let given = matrices.into_iter().flat_map(|m| m.values().flatten());
            let given: Vec<&RoutedShard> = given.collect();
            assert_eq!(given.len(), shards.len());
            for shard in given {
                let found: Vec<&MatrixEntry> = shards
                    .iter()
                    .map(|each| &each.entry)
                    .filter(|entry| shard.is_routing(entry))
                    .collect();
                assert_eq!(found.len(), 1);
                let group = shard.group.clone();
                let again = found[0].route(group, shard.list, at);
                assert_eq!(&again, shard);
            }
        }
    });
}

#[test]
fn the_same_request_plans_the_same_bytes() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = request.clone().into_repaired();
        let json = || {
            let plan = request.plan_shards().ok()?;
            serde_json::to_string(&plan).ok()
        };
        assert_eq!(json(), json());
    });
}

#[test]
fn every_group_gets_one_matrix_under_256_entries_numbered_from_one() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let routed =
            plan.route_outputs(&locate(1), LeftOutput::Omitted, OutputBytes(0));
        let Ok(RoutedOutputs { matrices, .. }) = routed else {
            return;
        };
        let groups: Vec<&JobGroup> =
            request.pools.iter().map(|p| &p.group).collect();
        assert!(matrices.keys().all(|group| groups.contains(&group)));
        matrices.iter().for_each(|(group, entries)| {
            assert!(entries.len() < 256);
            entries.iter().enumerate().for_each(|(nth, entry)| {
                let (index, total) = (nth.saturating_add(1), entries.len());
                assert_eq!(usize::from(entry.index.0), index);
                let name = format!("{group} {index}/{total} · {}", entry.pool);
                assert_eq!(entry.name.0, name);
            });
        });
    });
}

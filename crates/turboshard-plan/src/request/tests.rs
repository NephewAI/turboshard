//! Properties of whole plans, over generated graphs, pools and caches.

use std::collections::{BTreeMap, BTreeSet};

use bolero::check;

use super::*;
use crate::*;

mod support;

#[test]
fn every_planned_task_lands_on_exactly_one_runner() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((_, plan)) = request.solved() else {
            return;
        };
        let placed = plan.placed();
        let unique: BTreeSet<&TaskKey> = placed.iter().copied().collect();
        assert_eq!(unique.len(), placed.len(), "a task placed twice");
        assert_eq!(unique, plan.kept());
    });
}

#[test]
fn a_max_is_never_passed_and_a_group_never_exceeds_what_it_wanted() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        let limit = request.max.map_or(256, |max| max.0);
        for (group, RunnerCount(shards)) in plan.runners_per_group() {
            let wanted = plan.groups.get(&group).map(|summary| summary.wanted);
            assert!(shards <= limit);
            assert!(wanted.is_some_and(|RunnerCount(wanted)| shards <= wanted));
        }
    });
}

#[test]
fn a_fixed_fleet_never_gets_more_than_it_has_free() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        for (at, pool) in request.pools.iter().enumerate() {
            let placed = plan.shards.iter().filter(|s| s.pool.0 == at).count();
            let free = request.free.get(&pool.name).map_or(0, |free| free.0);
            let queued = plan.queues_on(&pool.name);
            assert!(
                pool.fleet == Fleet::Unlimited
                    || placed <= usize::from(free)
                    || queued
            );
        }
    });
}

#[test]
fn shards_set_up_only_what_their_tasks_need() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        let is_setup = |name: &&CapName| {
            matches!(
                request.capabilities.kind(name),
                Some(CapabilityKind::Setup(_))
            )
        };
        for shard in &plan.shards {
            let tasks = plan.tasks_of(shard);
            let needs = tasks.flat_map(|task| task.needs.iter());
            let needed: BTreeSet<CapName> =
                needs.filter(is_setup).cloned().collect();
            assert_eq!(shard.setup, needed);
            for (name, flag) in &shard.entry.needs {
                assert_eq!(*flag == Flag::On, needed.contains(name));
            }
        }
    });
}

#[test]
fn the_same_request_plans_the_same_bytes() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = request.clone().repaired();
        let json = || request.plan().and_then(|plan| plan.to_json()).ok();
        let first = json();
        assert_eq!(first, json());
        let parsed = first
            .map(|json| serde_json::from_str::<serde_json::Value>(&json.0));
        let version = parsed
            .map(|parsed| parsed.map(|json| json.get("version").cloned()));
        assert!(
            version.is_none_or(
                |version| version.is_ok_and(|v| v == Some(1.into()))
            )
        );
    });
}

#[test]
fn every_group_gets_one_matrix_under_256_entries_numbered_from_one() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        let Ok(matrices) = plan.matrices() else {
            return;
        };
        let groups: Vec<&JobGroup> =
            request.pools.iter().map(|p| &p.group).collect();
        assert!(matrices.keys().all(|group| groups.contains(&group)));
        for (group, entries) in &matrices {
            assert!(entries.len() < 256);
            for (nth, entry) in entries.iter().enumerate() {
                let (index, total) = (nth.saturating_add(1), entries.len());
                assert_eq!(usize::from(entry.index.0), index);
                let name = format!("{group} {index}/{total} · {}", entry.pool);
                assert_eq!(entry.name.0, name);
            }
        }
    });
}

#[test]
fn an_entry_carries_its_pools_profile() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        for shard in &plan.shards {
            let Some(pool) = request.pool_of(shard) else {
                return;
            };
            let entry = &shard.entry;
            assert_eq!(entry.pool, pool.name);
            assert_eq!(entry.cpus, pool.shard.cpus);
            assert_eq!(entry.ram, pool.shard.ram());
            assert_eq!(entry.concurrency, pool.shard.concurrency);
            assert_eq!(entry.workers, pool.shard.workers());
            let has: BTreeSet<&CapName> = entry.has.keys().collect();
            assert_eq!(has, pool.has.iter().collect::<BTreeSet<_>>());
        }
    });
}

#[test]
fn an_entry_lists_its_tasks_shortest_first_within_its_seconds() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((_, plan)) = request.solved() else {
            return;
        };
        for shard in &plan.shards {
            let tasks = shard.entry.tasks.values();
            let seconds: Vec<u32> = tasks.map(|task| task.seconds.0).collect();
            let sum = seconds
                .iter()
                .fold(0u32, |sum, each| sum.saturating_add(*each));
            assert!(seconds.windows(2).all(|pair| pair.first() <= pair.get(1)));
            assert!(shard.entry.seconds.0 <= sum);
            assert!(seconds.iter().all(|each| *each <= shard.entry.seconds.0));
        }
    });
}

#[test]
fn every_planned_task_is_listed_or_reached_and_has_a_script() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        let reachable = request.planned_ids();
        for task in &plan.tasks {
            let script = request.task(&task.id).map(|task| task.script);
            assert!(reachable.contains(&task.id));
            assert_eq!(script, Some(Script::Present));
        }
    });
}

#[test]
fn a_forced_run_plans_every_task_planning_reaches() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = PlanRequest {
            force: Force::On,
            sample: Sample(0),
            defer_to: None,
            ..request.clone()
        };
        let Some((request, plan)) = request.solved() else {
            return;
        };
        let planned: BTreeSet<TaskKey> =
            plan.kept().into_iter().cloned().collect();
        assert_eq!(planned, request.planned_ids());
    });
}

#[test]
fn misses_keeps_what_the_cache_lacks_and_a_null_hash_is_a_miss() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = request.selecting(SelectRun::Misses, Uncacheable::Always);
        let Some((request, plan)) = request.solved() else {
            return;
        };
        let kept = plan.kept();
        for id in request.planned_ids() {
            let Some(task) = request.task(&id) else {
                continue;
            };
            let answer =
                task.hash.as_ref().and_then(|hash| request.cache.get(hash));
            let hit = task.cacheable == Cacheable::Cached
                && answer == Some(&CacheState::Hit);
            assert_eq!(kept.contains(&id), !hit);
        }
    });
}

#[test]
fn affected_keeps_the_file_based_scope() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request =
            request.selecting(SelectRun::Affected, Uncacheable::Affected);
        let Some((request, plan)) = request.solved() else {
            return;
        };
        let kept = plan.kept();
        for id in request.planned_ids() {
            let scope = request.task(&id).map(|task| task.scope);
            assert_eq!(kept.contains(&id), scope == Some(Scope::Affected));
        }
    });
}

#[test]
fn a_cache_false_task_follows_the_uncacheable_rule() {
    check!().with_type::<(PlanRequest, Uncacheable)>().for_each(
        |(request, rule)| {
            let request = request.selecting(SelectRun::Misses, *rule);
            let Some((request, plan)) = request.solved() else {
                return;
            };
            let kept = plan.kept();
            let uncached = |task: &&Task| task.cacheable == Cacheable::Uncached;
            for id in request.planned_ids() {
                let Some(task) = request.task(&id).filter(uncached) else {
                    continue;
                };
                let affected = task.scope == Scope::Affected;
                let want = match rule {
                    Uncacheable::Always => true,
                    Uncacheable::Affected => affected,
                    Uncacheable::Never => false,
                };
                assert_eq!(kept.contains(&id), want);
            }
        },
    );
}

#[test]
fn sample_keeps_every_nth_task_of_those_selected() {
    check!().with_type::<(PlanRequest, Sample)>().for_each(
        |(request, sample)| {
            let all = PlanRequest {
                sample: Sample(0),
                defer_to: None,
                ..request.clone()
            };
            let some = PlanRequest {
                sample: *sample,
                defer_to: None,
                ..request.clone()
            };
            let (Some((_, all)), Some((_, some))) =
                (all.solved(), some.solved())
            else {
                return;
            };
            let every = usize::try_from(sample.0).unwrap_or(1).max(1);
            let want: Vec<&TaskKey> = all
                .tasks
                .iter()
                .map(|task| &task.id)
                .step_by(every)
                .collect();
            let got: Vec<&TaskKey> =
                some.tasks.iter().map(|task| &task.id).collect();
            assert_eq!(got, want);
        },
    );
}

#[test]
fn a_task_needs_its_tags_and_every_need_traces_back_to_a_tag() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        for task in &plan.tasks {
            let needs: BTreeSet<CapName> = task.needs.iter().cloned().collect();
            assert!(request.own_needs(&task.id).is_subset(&needs));
            assert!(needs.is_subset(&request.tagged_needs(&task.id)));
        }
    });
}

#[test]
fn a_shard_runs_on_a_pool_that_has_every_host_need_and_refuses_none() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        for shard in &plan.shards {
            let Some(pool) = request.pool_of(shard) else {
                return;
            };
            for task in plan.tasks_of(shard) {
                let hosts = request.host_needs(task);
                assert!(hosts.iter().all(|need| pool.has.contains(need)));
                assert!(
                    task.needs.iter().all(|need| !pool.refuses.contains(need))
                );
                assert!(
                    request
                        .pins_of(&task.id)
                        .iter()
                        .all(|pin| **pin == pool.name)
                );
            }
        }
    });
}

#[test]
fn a_unit_holds_one_set_of_host_needs_and_a_shard_holds_whole_units() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        for task in &plan.tasks {
            let Some(unit) = plan.units.get(task.unit.0) else {
                return;
            };
            assert_eq!(request.host_needs(task), unit.host);
            assert!(unit.tasks.contains(&task.id));
        }
        for shard in &plan.shards {
            let units =
                shard.units.iter().filter_map(|at| plan.units.get(at.0));
            let tasks: BTreeSet<&TaskKey> =
                units.flat_map(|unit| &unit.tasks).collect();
            assert_eq!(tasks, shard.planned.iter().collect::<BTreeSet<_>>());
        }
    });
}

#[test]
fn same_package_dependencies_with_the_same_host_needs_share_a_shard() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let units = Units {
            same_package: SamePackage::Join,
            ..request.units
        };
        let request = PlanRequest {
            units,
            ..request.selecting(SelectRun::Misses, Uncacheable::Always)
        };
        let Some((request, plan)) = request.solved() else {
            return;
        };
        for task in &plan.tasks {
            let deps =
                request.task(&task.id).into_iter().flat_map(|own| &own.deps);
            for dep in deps.filter(|dep| dep.package == task.id.package) {
                let Some(other) = plan.planned(dep) else {
                    continue;
                };
                if request.host_needs(task) == request.host_needs(other) {
                    assert_eq!(task.unit, other.unit);
                }
            }
        }
    });
}

#[test]
fn deferred_tasks_are_covered_by_the_other_run_and_rescued() {
    check!().with_type::<(PlanRequest, Vec<bool>)>().for_each(
        |(request, picks)| {
            let Some((plain, before)) = request.standalone().solved() else {
                return;
            };
            let (deferring, runs) = plain.deferring(&before, picks);
            let Ok(after) = deferring.plan() else {
                return;
            };
            let left: BTreeSet<&TaskKey> = after.deferred.iter().collect();
            let both: BTreeSet<&TaskKey> =
                after.kept().union(&left).copied().collect();
            assert!(after.kept().is_disjoint(&left));
            assert_eq!(both, before.kept());
            assert_eq!(after.rescued(), left);
            assert_eq!(
                usize::try_from(after.skipped.deferred.0).ok(),
                Some(left.len())
            );
            for id in &left {
                let hash = plain.task(id).and_then(|task| task.hash.as_ref());
                assert_eq!(runs.get(*id), hash);
            }
        },
    );
}

#[test]
fn nothing_a_remaining_task_depends_on_is_left_out() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let plain = PlanRequest {
            defer_to: None,
            force: Force::On,
            ..request.clone()
        };
        let Some((plain, before)) = plain.solved() else {
            return;
        };
        let runs = before
            .tasks
            .iter()
            .filter_map(|t| Some((t.id.clone(), t.hash.clone()?)));
        let deferring = PlanRequest {
            defer_to: Some(OtherPlan {
                runs: runs.collect(),
            }),
            ..plain
        };
        let Ok(after) = deferring.plan() else { return };
        for id in after.kept() {
            let deps =
                deferring.task(id).into_iter().flat_map(|task| &task.deps);
            assert!(deps.into_iter().all(|dep| !after.deferred.contains(dep)));
        }
    });
}

#[test]
fn a_matrix_over_its_limit_drops_its_hashes_and_one_under_it_keeps_them() {
    check!()
        .with_type::<(PlanRequest, u16)>()
        .for_each(|(request, limit)| {
            let Some((_, plan)) = request.solved() else {
                return;
            };
            let limit = MatrixLimit(usize::from(*limit));
            let Ok(matrices) = plan.matrices_within(limit) else {
                return;
            };
            for (group, entries) in &matrices {
                let own = plan.group(group);
                let size = |entries: &[&MatrixEntry]| {
                    serde_json::to_vec(entries).map_or(0, |b| b.len())
                };
                let full: Vec<&MatrixEntry> =
                    own.iter().map(|shard| &shard.entry).collect();
                let kept = entries.iter().any(|entry| {
                    entry.tasks.values().any(|t| t.hash.is_some())
                });
                assert_eq!(
                    kept,
                    Plan::lists_hashes(&own) && size(&full) <= limit.0
                );
                assert!(
                    !kept
                        || size(&entries.iter().collect::<Vec<_>>()) <= limit.0
                );
            }
        });
}

#[test]
fn the_run_wide_env_and_overlays_render_for_each_shard() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        for shard in &plan.shards {
            let Some(ctx) = request.context_of(shard) else {
                return;
            };
            let env = request.env.iter();
            let want: BTreeMap<_, _> = env
                .filter_map(|(var, template)| {
                    Some((var.clone(), template.render(&ctx).ok()?))
                })
                .collect();
            assert_eq!(shard.entry.env, want);
            for (id, matrix_task) in &shard.entry.tasks {
                assert_eq!(matrix_task.env, request.expected_env(id, &ctx));
            }
        }
    });
}

#[test]
fn runs_on_is_rendered_per_shard() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        for shard in &plan.shards {
            let (Some(ctx), Some(pool)) =
                (request.context_of(shard), request.pool_of(shard))
            else {
                return;
            };
            let want = match &pool.runs_on {
                RunsOn::Label(template) => {
                    template.render(&ctx).map(RenderedRunsOn::Label).ok()
                }
                RunsOn::Labels(labels) => {
                    Some(RenderedRunsOn::Labels(labels.clone()))
                }
                RunsOn::Group { group, labels } => {
                    Some(RenderedRunsOn::Group {
                        group: group.clone(),
                        labels: labels.clone(),
                    })
                }
            };
            assert_eq!(Some(&shard.entry.runs_on), want.as_ref());
        }
    });
}

#[test]
fn explain_gives_a_reason_at_each_step_a_requested_task_reaches() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        let placed = [
            Step::Select,
            Step::Needs,
            Step::Weigh,
            Step::Unit,
            Step::Eligible,
            Step::Runners,
            Step::Placed,
        ];
        assert_eq!(plan.explanations.len(), request.explain.len());
        for (asked, explanation) in
            request.explain.iter().zip(&plan.explanations)
        {
            let steps: Vec<Step> =
                explanation.reasons.iter().map(|r| r.step).collect();
            assert_eq!(&explanation.task, asked);
            assert_eq!(steps.first(), Some(&Step::Select));
            assert!(plan.planned(asked).is_none() || steps == placed);
            assert!(
                !plan.deferred.contains(asked)
                    || steps.last() == Some(&Step::Deferred)
            );
        }
    });
}

#[test]
fn a_bad_name_fails_with_a_config_error() {
    check!()
        .with_type::<(PlanRequest, TaskKey, Task, CapName, PoolName)>()
        .for_each(|(request, id, task, cap, pool)| {
            let mut request = request.clone().repaired();
            let known = request.capabilities.kind(cap).is_some();
            let pooled = request.pools.iter().any(|each| each.name == *pool);
            let tags = vec![Tag::Needs(cap.clone()), Tag::Pool(pool.clone())];
            request.tasks.insert(
                id.clone(),
                Task {
                    tags,
                    package_tags: Vec::new(),
                    ..task.clone()
                },
            );
            let error = request.plan().err().map(|error| error.kind());
            assert!(known && pooled || error == Some(ErrorKind::Config));
        });
}

#[test]
fn a_cap_below_a_groups_classes_fails_as_a_routing_error() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, _)) = request.solved() else {
            return;
        };
        let tight = PlanRequest {
            max: Some(Max(1)),
            ..request
        };
        match tight.plan() {
            Err(error) => assert_eq!(error.kind(), ErrorKind::Routing),
            Ok(plan) => {
                assert!(plan.runners_per_group().values().all(|c| c.0 <= 1));
            }
        }
    });
}

#[test]
fn free_runners_decide_how_many_a_fixed_fleet_takes() {
    check!().with_type::<(PlanRequest, FreeRunners)>().for_each(
        |(request, free)| {
            let Some((mut request, _)) = request.solved() else {
                return;
            };
            let Some(pool) = request.pools.first_mut() else {
                return;
            };
            pool.fleet = Fleet::Fixed;
            let name = pool.name.clone();
            request.free = BTreeMap::from([(name.clone(), *free)]);
            let Ok(plan) = request.plan() else { return };
            let placed =
                plan.shards.iter().filter(|shard| shard.pool.0 == 0).count();
            assert!(placed <= usize::from(free.0) || plan.queues_on(&name));
        },
    );
}

#[test]
fn an_unlisted_template_variable_fails_the_plan_before_any_shard() {
    check!()
        .with_type::<(PlanRequest, TemplateVariable, EnvVar)>()
        .for_each(|(request, name, var)| {
            let mut request = request.clone().repaired();
            let Ok(template) = format!("{{{name}}}").parse() else {
                return;
            };
            request.vars.remove(name);
            request.env.insert(var.clone(), template);
            let error = request.plan().err().map(|error| error.kind());
            assert_eq!(error, Some(ErrorKind::Config));
        });
}

#[test]
fn an_overlay_naming_nothing_or_setting_what_the_task_keeps_out_fails() {
    check!()
        .with_type::<(PlanRequest, TaskKey, Task, OverlayName)>()
        .for_each(|(request, id, task, overlay)| {
            let request =
                request.clone().repaired().tagged_env(id, task, overlay);
            let missing = request.plan().err();
            assert!(matches!(missing, Some(PlanError::UnknownOverlay { .. })));
            let setting =
                request.with_overlay(overlay, Overlay::setting_z(Vec::new()));
            let outside = setting.plan().err();
            assert!(matches!(
                outside,
                Some(PlanError::OverlayOutsidePassThrough { .. })
            ));
            let excepting = Overlay::setting_z(vec![id.clone()]);
            let excepted = request.with_overlay(overlay, excepting).plan();
            let blamed = match excepted {
                Err(PlanError::OverlayOutsidePassThrough { task, .. }) => {
                    Some(task)
                }
                _ => None,
            };
            assert!(blamed.is_none_or(|blamed| blamed != *id));
        });
}

#[test]
fn a_group_wanting_more_than_the_matrix_holds_warns_and_stays_under_256() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let heavy = request.weighed_at(Seconds(4_000_000));
        let Some((_, plan)) = heavy.solved() else {
            return;
        };
        let warned = plan
            .notes
            .iter()
            .any(|note| matches!(note, Note::MatrixFull { .. }));
        assert_eq!(warned, !plan.tasks.is_empty());
        assert!(
            plan.runners_per_group()
                .values()
                .all(|count| count.0 <= 256)
        );
        assert!(plan.groups.values().all(|summary| summary.wanted.0 <= 256));
        for pool in &heavy.pools {
            let on_pool = |note: &Note| match note {
                Note::Queued { pool: name, .. } => *name == pool.name,
                Note::MatrixFull { .. } => false,
            };
            let queued = plan.notes.iter().any(on_pool);
            assert_eq!(plan.queues_on(&pool.name), queued);
        }
    });
}

#[test]
fn the_left_matrices_hold_the_rescue_shards_and_runners_on_counts_by_pool() {
    check!().with_type::<(PlanRequest, Vec<bool>)>().for_each(
        |(request, picks)| {
            let Some((plain, before)) = request.standalone().solved() else {
                return;
            };
            let (deferring, _) = plain.deferring(&before, picks);
            let Ok(after) = deferring.plan() else { return };
            let Ok(left) = after.left_matrices() else {
                return;
            };
            for (group, entries) in &left {
                let name = group.0.strip_prefix("left-").map(JobGroup::from);
                let own = name.iter().flat_map(|group| {
                    after.left.iter().filter(move |s| s.entry.group == *group)
                });
                assert_eq!(entries.len(), own.count());
            }
            for pool in &deferring.pools {
                let count = after
                    .shards
                    .iter()
                    .filter(|shard| shard.entry.pool == pool.name)
                    .count();
                assert_eq!(usize::from(after.runners_on(&pool.name).0), count);
            }
        },
    );
}

#[test]
fn full_fixed_fleets_queue_or_fail_as_on_full_says() {
    check!().with_type::<(PlanRequest, OnFull)>().for_each(
        |(request, on_full)| {
            let Some((mut request, _)) = request.standalone().solved() else {
                return;
            };
            for pool in &mut request.pools {
                pool.fleet = Fleet::Fixed;
                pool.on_full = *on_full;
            }
            request.free.clear();
            match (on_full, request.plan()) {
                (OnFull::Fail, Ok(plan)) => assert!(plan.tasks.is_empty()),
                (OnFull::Queue, Ok(plan)) => {
                    assert!(
                        plan.shards
                            .iter()
                            .all(|shard| plan.queues_on(&shard.entry.pool))
                    );
                }
                (_, Err(error)) => assert_eq!(error.kind(), ErrorKind::Routing),
            }
        },
    );
}

#[test]
fn tasks_sharing_a_prerequisite_heavier_than_the_limit_share_a_unit() {
    check!().with_type::<(Seconds, Option<Seconds>)>().for_each(
        |(weight, limit)| {
            let limit = limit.unwrap_or_default();
            let request = PlanRequest::sharing_a_prerequisite(*weight, limit);
            let Ok(plan) = request.plan() else { return };
            let units: Vec<_> =
                plan.tasks.iter().map(|task| task.unit).collect();
            let together = plan.units.iter().any(|unit| unit.tasks.len() == 2);
            assert_eq!(units.len(), 2);
            assert_eq!(together, limit.0 > 0 && weight.0 > limit.0);
        },
    );
}

//! Property tests for what a shard renders and explains.

use std::collections::{BTreeMap, BTreeSet};

use bolero::check;

use super::*;

#[test]
fn the_run_wide_env_and_overlays_render_for_each_shard() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let shards = plan
            .shards
            .iter()
            .filter_map(|shard| Some((shard, request.context_of(shard)?)));
        shards.for_each(|(shard, ctx)| {
            let env = request.env.iter();
            let want: BTreeMap<_, _> = env
                .filter_map(|(var, template)| {
                    Some((var.clone(), template.render_shard(&ctx).ok()?))
                })
                .collect();
            assert_eq!(shard.entry.env, want);
            shard.entry.tasks.iter().for_each(|matrix_task| {
                assert_eq!(
                    matrix_task.env,
                    request.expected_env(&matrix_task.id, &ctx)
                );
            });
        });
    });
}

#[test]
fn runs_on_is_rendered_per_shard() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let shards = plan.shards.iter().filter_map(|shard| {
            let (ctx, pool) =
                (request.context_of(shard)?, request.pool_of(shard)?);
            Some((shard, ctx, pool))
        });
        shards.for_each(|(shard, ctx, pool)| {
            let want = match &pool.runs_on {
                RunsOn::Label(template) => {
                    template.render_shard(&ctx).map(RenderedRunsOn::Label).ok()
                }
                RunsOn::Labels(labels) => {
                    Some(RenderedRunsOn::Labels(labels.clone()))
                }
                RunsOn::Group(own) => Some(RenderedRunsOn::Group {
                    group: own.group.clone(),
                    labels: own.labels.clone(),
                }),
            };
            assert_eq!(Some(&shard.entry.runs_on), want.as_ref());
        });
    });
}

#[test]
fn explain_gives_a_reason_at_each_step_a_requested_task_reaches() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let placed = [
            PlanStep::Select,
            PlanStep::Needs,
            PlanStep::Weigh,
            PlanStep::Unit,
            PlanStep::Eligible,
            PlanStep::Runners,
            PlanStep::Placed,
        ];
        assert_eq!(plan.explanations.len(), request.explain.len());
        request.explain.iter().zip(&plan.explanations).for_each(
            |(asked, explanation)| {
                let steps: Vec<PlanStep> =
                    explanation.reasons.iter().map(|r| r.step).collect();
                assert_eq!(&explanation.task, asked);
                assert_eq!(steps.first(), Some(&PlanStep::Select));
                assert!(plan.planned_tasks(asked).is_none() || steps == placed);
                assert!(
                    !plan.deferred.contains(asked)
                        || steps.last() == Some(&PlanStep::Deferred)
                );
            },
        );
    });
}

#[test]
fn an_unlisted_template_variable_fails_the_plan_before_any_shard() {
    check!()
        .with_type::<(PlanRequest, TemplateVariable, EnvVar)>()
        .for_each(|(request, name, var)| {
            let mut request = request.clone().into_repaired();
            let Ok(template) = format!("{{{name}}}").parse() else {
                return;
            };
            request.vars.remove(name);
            request.env.insert(var.clone(), template);
            assert!(request.plan_shards().is_err());
        });
}

/// Returns the request with parts on every task, made from the task's id.
fn give_parts(request: &PlanRequest) -> PlanRequest {
    let tasks = request.tasks.clone().map_tasks(|key, task| TurboTask {
        parts: Some(TaskHashParts::from_full_hashes(
            &key.to_string(),
            "inputs",
            None,
            "definition",
            ["SEED=value"],
        )),
        ..task
    });
    PlanRequest {
        tasks,
        ..request.clone()
    }
}

#[test]
fn a_matrix_task_carries_the_parts_of_its_task() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = give_parts(request).solve_repaired() else {
            return;
        };
        let matrix_tasks =
            plan.shards.iter().flat_map(|shard| &shard.entry.tasks);
        for matrix_task in matrix_tasks {
            let task = request.tasks.find_task(&matrix_task.id).unwrap();
            assert!(task.parts.is_some());
            assert_eq!(matrix_task.parts, task.parts);
        }
    });
}

#[test]
fn an_entry_holds_each_setup_it_runs_for_the_tasks_tagged_before_it() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        for shard in &plan.shards {
            let entry = &shard.entry;
            let tagged = entry.tasks.iter().flat_map(|matrix_task| {
                let task = request.tasks.find_task(&matrix_task.id).unwrap();
                task.all_tags().filter_map(move |tag| match tag {
                    TaskTag::Before(cap) => Some((cap, &matrix_task.id)),
                    _ => None,
                })
            });
            let mut want: BTreeMap<CapName, BTreeSet<TaskKey>> =
                BTreeMap::new();
            for (cap, id) in tagged
                .filter(|(cap, _)| entry.needs.get(*cap) == Some(&CapFlag::On))
            {
                want.entry(cap.clone()).or_default().insert(id.clone());
            }
            assert_eq!(entry.holds, want);
        }
    });
}

#[test]
fn an_entry_lists_the_hashes_of_the_dependencies_it_does_not_run() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        for shard in &plan.shards {
            let entry = &shard.entry;
            let runs: BTreeSet<&TaskKey> =
                entry.tasks.iter().map(|task| &task.id).collect();
            let tasks = entry.tasks.iter();
            let tasks =
                tasks.filter_map(|task| request.tasks.find_task(&task.id));
            let outside: BTreeMap<_, _> = tasks
                .flat_map(|task| task.deps.iter())
                .map(|dep| request.tasks.get(dep.0).unwrap())
                .filter(|(key, _)| !runs.contains(key))
                .filter_map(|(key, task)| {
                    Some((key.clone(), task.hash.clone()?))
                })
                .collect();
            assert_eq!(entry.dependencies, outside);
        }
    });
}

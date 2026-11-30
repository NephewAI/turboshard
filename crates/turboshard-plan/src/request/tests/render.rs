//! Properties of what a shard renders and explains.

use std::collections::BTreeMap;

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
                RunsOn::Group { group, labels } => {
                    Some(RenderedRunsOn::Group {
                        group: group.clone(),
                        labels: labels.clone(),
                    })
                }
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

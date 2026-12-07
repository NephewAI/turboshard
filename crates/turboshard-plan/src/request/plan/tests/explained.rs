//! Property tests for what explanations say.

use bolero::check;

use super::*;

#[test]
fn a_selection_reason_says_whether_the_task_was_kept_dropped_or_not_planned() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.explain_every_task() else {
            return;
        };
        let planned = request.planned_ids();
        plan.explanations.iter().for_each(|explanation| {
            let id = &explanation.task;
            let kept =
                plan.planned_tasks(id).is_some() || plan.deferred.contains(id);
            let want = match (planned.contains(id), kept) {
                (false, _) => "; not planned",
                (true, true) => "; kept (",
                (true, false) => "; dropped (",
            };
            assert!(explanation.reason_text(PlanStep::Select).contains(want));
        });
    });
}

#[test]
fn a_placed_tasks_reasons_say_its_weight_unit_runners_and_shard() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((_, plan)) = request.explain_every_task() else {
            return;
        };
        let planned = plan
            .explanations
            .iter()
            .filter_map(|exp| Some((exp, plan.planned_tasks(&exp.task)?)));
        planned.for_each(|(exp, task)| {
            let shard = &task.shard;
            let group = &shard.group;
            let own = plan.group_shards(group).len();
            let wanted = plan.groups.get(group).map_or(0, |g| g.wanted.0);
            let weighed =
                format!("{} ms, from ", task.weight.duration.as_millis());
            let unit = format!("unit {} with ", task.unit.0);
            let took = format!("group {group} took {own} runners");
            let placed = format!("placed in shard {group}/{}", shard.index.0);
            let weigh = exp.reason_text(PlanStep::Weigh);
            assert!(weigh.starts_with(&weighed));
            assert!(weigh.contains(&task.weight.source.describe_origin()));
            assert!(exp.reason_text(PlanStep::Unit).starts_with(&unit));
            let runners = exp.reason_text(PlanStep::Runners);
            assert_eq!(runners, format!("{took}, of {wanted} wanted"));
            assert_eq!(exp.reason_text(PlanStep::Placed), placed);
        });
    });
}

#[test]
fn a_placed_tasks_eligible_pools_include_the_pool_of_its_shard() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((_, plan)) = request.explain_every_task() else {
            return;
        };
        let planned = plan.explanations.iter().filter_map(|explanation| {
            Some((explanation, plan.planned_tasks(&explanation.task)?))
        });
        planned.for_each(|(explanation, task)| {
            let own = plan.group_shards(&task.shard.group);
            let shard = own.iter().find(|s| s.entry.index == task.shard.index);
            let pool = shard.map(|shard| shard.entry.pool.0.as_str());
            let eligible = explanation.reason_text(PlanStep::Eligible);
            let names = eligible.strip_prefix("eligible pools: ");
            let listed = names.is_some_and(|names| {
                names.split(' ').any(|name| Some(name) == pool)
            });
            assert!(listed, "{eligible}");
        });
    });
}

//! Properties of what explanations say.

use bolero::check;

use super::*;

#[test]
fn a_selection_reason_says_whether_the_task_was_kept_dropped_or_not_planned() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.explained() else {
            return;
        };
        let planned = request.planned_ids();
        plan.explanations.iter().for_each(|explanation| {
            let id = &explanation.task;
            let kept = plan.planned(id).is_some() || plan.deferred.contains(id);
            let want = match (planned.contains(id), kept) {
                (false, _) => "; not planned",
                (true, true) => "; kept (",
                (true, false) => "; dropped (",
            };
            assert!(explanation.text(Step::Select).contains(want));
        });
    });
}

#[test]
fn a_placed_tasks_reasons_say_its_weight_unit_runners_and_shard() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((_, plan)) = request.explained() else {
            return;
        };
        let planned = plan.explanations.iter().filter_map(|explanation| {
            Some((explanation, plan.planned(&explanation.task)?))
        });
        planned.for_each(|(explanation, task)| {
            let shard = &task.shard;
            let group = &shard.group;
            let own = plan.group(group).len();
            let wanted = plan.groups.get(group).map_or(0, |g| g.wanted.0);
            let weighed = format!("{} ms, from ", task.weight.duration.0);
            let unit = format!("unit {} with ", task.unit.0);
            let took = format!("group {group} took {own} runners");
            let placed = format!("placed in shard {group}/{}", shard.index.0);
            assert!(explanation.text(Step::Weigh).starts_with(&weighed));
            assert!(explanation.text(Step::Unit).starts_with(&unit));
            let runners = explanation.text(Step::Runners);
            assert_eq!(runners, format!("{took}, of {wanted} wanted"));
            assert_eq!(explanation.text(Step::Placed), placed);
        });
    });
}

#[test]
fn a_placed_tasks_eligible_pools_include_the_pool_of_its_shard() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((_, plan)) = request.explained() else {
            return;
        };
        let planned = plan.explanations.iter().filter_map(|explanation| {
            Some((explanation, plan.planned(&explanation.task)?))
        });
        planned.for_each(|(explanation, task)| {
            let own = plan.group(&task.shard.group);
            let shard = own.iter().find(|s| s.entry.index == task.shard.index);
            let pool = shard.map(|shard| shard.entry.pool.0.as_str());
            let eligible = explanation.text(Step::Eligible);
            let names = eligible.strip_prefix("eligible pools: ");
            let listed = names.is_some_and(|names| {
                names.split(' ').any(|name| Some(name) == pool)
            });
            assert!(listed, "{eligible}");
        });
    });
}

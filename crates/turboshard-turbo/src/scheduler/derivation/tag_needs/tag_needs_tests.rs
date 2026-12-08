//! Properties that the run derives the same capabilities as the planner planned
//! with.

use bolero::check;
use turboshard_plan::{TaskList, TurboTask};

use super::*;

#[test]
fn the_run_asks_the_capabilities_the_planner_planned_with() {
    check!()
        .with_type::<(TagRules, TaskKey, TurboTask)>()
        .for_each(|(rules, id, task)| {
            let task = TurboTask {
                deps: Vec::new(),
                ..task.clone()
            };
            let planned = rules.tag_tasks(
                TaskList::new(vec![(id.clone(), task.clone())])
                    .unwrap_or_default(),
            );
            let planned: BTreeSet<CapName> = planned
                .iter()
                .flat_map(|(_, task)| task.all_tags())
                .filter_map(|tag| match tag {
                    TaskTag::Needs(cap) => Some(cap.clone()),
                    _ => None,
                })
                .collect();
            let strings = |tags: &[TaskTag]| -> Vec<String> {
                tags.iter().map(ToString::to_string).collect()
            };
            let asked = read_tag_needs(
                rules,
                id,
                strings(&task.tags),
                strings(&task.package_tags),
            );
            assert_eq!(asked, planned);
        });
}

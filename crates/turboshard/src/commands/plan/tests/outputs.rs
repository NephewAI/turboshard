//! The outputs and plan.json of a plan.

use std::collections::BTreeMap;

use bolero::check;
use turboshard_plan::JobGroup;

use super::support::{CaseBudget, Failure, PlanCase, PlanSetup, PlanWorkspace};

/// How many workspaces each property runs.
static OUTPUTS: CaseBudget = CaseBudget::with_few_cases();
static REPLANS: CaseBudget = CaseBudget::with_few_cases();
static FILES: CaseBudget = CaseBudget::with_few_cases();

#[test]
fn the_outputs_and_summary_follow_the_planned_tasks_and_groups() {
    check!().with_type::<PlanWorkspace>().for_each(|workspace| {
        if !OUTPUTS.spend_case() {
            return Ok(());
        }
        let case = PlanCase::open_case(workspace)?;
        let outcome = case.plan_with(&PlanSetup::for_run(1))?;
        let scripted = workspace.scripted_tasks(case.id);
        assert_eq!(outcome.planned_task_ids(), scripted);
        assert_eq!(outcome.list_task_ids("matrices")?, scripted);
        assert!(!outcome.has_output("left"));
        let counts: BTreeMap<JobGroup, usize> =
            serde_json::from_str(outcome.output_text("counts")?)?;
        let matrices = outcome.read_matrices("matrices")?;
        let empty = scripted.is_empty().to_string();
        let tasks = scripted.len().to_string();
        assert_eq!(outcome.output_text("empty")?, empty);
        assert_eq!(outcome.output_text("tasks")?, tasks);
        matrices.iter().for_each(|(group, entries)| {
            let shards = entries.len();
            assert_eq!(counts.get(group), Some(&shards));
            assert!(outcome.has_summary_row(group, shards), "{group}");
        });
        let total: u64 = matrices
            .keys()
            .map(|group| outcome.planned_seconds_of(group))
            .sum();
        assert_eq!(outcome.output_text("seconds")?, total.to_string());
        Ok::<(), Failure>(())
    });
}

#[test]
fn the_same_inputs_give_the_same_plan_but_for_its_timings() {
    check!().with_type::<PlanWorkspace>().for_each(|workspace| {
        if !REPLANS.spend_case() {
            return Ok(());
        }
        let case = PlanCase::open_case(workspace)?;
        let first = case.plan_with(&PlanSetup::for_run(1))?;
        let again = case.plan_with(&PlanSetup::for_run(1))?;
        assert_eq!(first.file, again.file);
        assert_eq!(first.outputs, again.outputs);
        assert_eq!(first.summary, again.summary);
        Ok::<(), Failure>(())
    });
}

#[test]
fn plan_json_holds_the_plan_and_nothing_of_the_run() {
    check!().with_type::<PlanWorkspace>().for_each(|workspace| {
        if !FILES.spend_case() {
            return Ok(());
        }
        let case = PlanCase::open_case(workspace)?;
        let setup = PlanSetup::for_run(7)
            .with_input("vars", "spot=on")
            .with_input("max", "9")
            .with_input("explain", "nothing#here");
        let outcome = case.plan_with(&setup)?;
        let file = outcome.file.as_object();
        let has = |key: &str| file.is_some_and(|file| file.contains_key(key));
        assert!(has("shards") && has("hashes") && has("tasks"));
        assert!(
            !["turboshard", "turbo", "run", "inputs", "version"]
                .into_iter()
                .any(has)
        );
        assert!(outcome.log.contains("explain nothing#here"));
        Ok::<(), Failure>(())
    });
}

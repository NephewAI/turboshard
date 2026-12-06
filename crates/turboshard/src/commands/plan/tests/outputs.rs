//! The outputs and plan.json of a plan.

use std::collections::BTreeMap;

use bolero::check;
use serde_json::Value;
use turboshard_plan::JobGroup;

use super::support::{CaseBudget, Failure, PlanCase, PlanSetup, PlanWorkspace};

/// How many workspaces each property runs.
static MATRICES: CaseBudget = CaseBudget::with_few_cases();
static COUNTS: CaseBudget = CaseBudget::with_few_cases();
static SUMMARIES: CaseBudget = CaseBudget::with_few_cases();
static REPLANS: CaseBudget = CaseBudget::with_few_cases();
static FILES: CaseBudget = CaseBudget::with_few_cases();

#[test]
fn the_matrices_hold_exactly_the_planned_tasks() {
    check!().with_type::<PlanWorkspace>().for_each(|workspace| {
        if !MATRICES.spend_case() {
            return Ok(());
        }
        let case = PlanCase::open_case(workspace)?;
        let outcome = case.plan_with(&PlanSetup::for_run(1))?;
        let scripted = workspace.scripted_tasks(case.id);
        assert_eq!(outcome.planned_task_ids(), scripted);
        assert_eq!(outcome.list_task_ids("matrices")?, scripted);
        assert!(!outcome.has_output("left"));
        Ok::<(), Failure>(())
    });
}

#[test]
fn counts_match_the_matrices_and_empty_means_nothing_is_planned() {
    check!().with_type::<PlanWorkspace>().for_each(|workspace| {
        if !COUNTS.spend_case() {
            return Ok(());
        }
        let case = PlanCase::open_case(workspace)?;
        let outcome = case.plan_with(&PlanSetup::for_run(1))?;
        let counts: BTreeMap<JobGroup, usize> =
            serde_json::from_str(outcome.output_text("counts")?)?;
        let matrices = outcome.read_matrices("matrices")?;
        matrices.iter().for_each(|(group, entries)| {
            assert_eq!(counts.get(group), Some(&entries.len()));
        });
        let scripted = workspace.scripted_tasks(case.id);
        let empty = if scripted.is_empty() { "true" } else { "false" };
        assert_eq!(outcome.output_text("empty")?, empty);
        assert_eq!(outcome.output_text("tasks")?, scripted.len().to_string());
        Ok::<(), Failure>(())
    });
}

#[test]
fn the_summary_and_seconds_follow_each_groups_shards_pools_and_seconds() {
    check!().with_type::<PlanWorkspace>().for_each(|workspace| {
        if !SUMMARIES.spend_case() {
            return Ok(());
        }
        let case = PlanCase::open_case(workspace)?;
        let outcome = case.plan_with(&PlanSetup::for_run(1))?;
        let seconds = |group: &JobGroup| -> u64 {
            let at = format!("/groups/{group}/planned_seconds");
            let seconds = outcome.file.pointer(&at);
            seconds.and_then(Value::as_u64).unwrap_or(0)
        };
        let matrices = outcome.read_matrices("matrices")?;
        matrices.iter().for_each(|(group, entries)| {
            let (shards, planned) = (entries.len(), seconds(group));
            let pools = format!("box ×{shards}");
            let row = format!("| {group} | {shards} | {pools} | {planned} |");
            assert!(outcome.summary.contains(&row), "{row}");
        });
        let total: u64 = matrices.keys().map(seconds).sum();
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
fn plan_json_names_the_versions_the_run_and_the_inputs() {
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
        let file = &outcome.file;
        let text = |at: &str| file.pointer(at).and_then(Value::as_str);
        assert_eq!(text("/turbo/version"), Some("2.11.13"));
        assert_eq!(text("/turbo/hasher"), Some("shared-walk"));
        assert_eq!(text("/run/sha"), Some("d4f8ba57"));
        assert_eq!(text("/inputs/vars/spot"), Some("on"));
        assert_eq!(file.pointer("/run/id"), Some(&Value::from(7)));
        assert_eq!(file.pointer("/inputs/max"), Some(&Value::from(9)));
        assert!(outcome.log.contains("explain nothing#here"));
        Ok::<(), Failure>(())
    });
}

//! The outputs and plan.json of a plan.

use crate::tests::support::CaseCount;
use std::collections::BTreeMap;

use bolero::check;
use serde_json::Value;
use turboshard_plan::JobGroup;

use super::support::{Case, CaseBudget, Failure, Json, Setup, Workspace};

/// How many workspaces each property runs.
static MATRICES: CaseBudget = CaseBudget::with_cases(CaseCount::FEW);
static COUNTS: CaseBudget = CaseBudget::with_cases(CaseCount::FEW);
static SUMMARIES: CaseBudget = CaseBudget::with_cases(CaseCount::FEW);
static REPLANS: CaseBudget = CaseBudget::with_cases(CaseCount::FEW);
static FILES: CaseBudget = CaseBudget::with_cases(CaseCount::FEW);

#[test]
fn the_matrices_hold_exactly_the_planned_tasks() {
    check!().with_type::<Workspace>().for_each(|workspace| {
        if !MATRICES.spend_case() {
            return Ok(());
        }
        let case = Case::open(workspace)?;
        let outcome = case.plan(&Setup::run(1))?;
        let scripted = workspace.scripted(case.id);
        assert_eq!(outcome.planned(), scripted);
        assert_eq!(outcome.listed("matrices")?, scripted);
        assert!(!outcome.has("left"));
        Ok::<(), Failure>(())
    });
}

#[test]
fn counts_match_the_matrices_and_empty_means_nothing_is_planned() {
    check!().with_type::<Workspace>().for_each(|workspace| {
        if !COUNTS.spend_case() {
            return Ok(());
        }
        let case = Case::open(workspace)?;
        let outcome = case.plan(&Setup::run(1))?;
        let counts: BTreeMap<JobGroup, usize> =
            serde_json::from_str(outcome.output("counts")?)?;
        let matrices = outcome.matrices("matrices")?;
        matrices.iter().for_each(|(group, entries)| {
            assert_eq!(counts.get(group), Some(&entries.len()));
        });
        let scripted = workspace.scripted(case.id);
        let empty = if scripted.is_empty() { "true" } else { "false" };
        assert_eq!(outcome.output("empty")?, empty);
        assert_eq!(outcome.output("tasks")?, scripted.len().to_string());
        Ok::<(), Failure>(())
    });
}

#[test]
fn the_summary_and_seconds_follow_each_groups_shards_pools_and_seconds() {
    check!().with_type::<Workspace>().for_each(|workspace| {
        if !SUMMARIES.spend_case() {
            return Ok(());
        }
        let case = Case::open(workspace)?;
        let outcome = case.plan(&Setup::run(1))?;
        let seconds = |group: &JobGroup| -> u64 {
            let name = group.to_string();
            let at = ["groups", name.as_str(), "planned_seconds"];
            Json::at(&outcome.file, &at)
                .and_then(Value::as_u64)
                .unwrap_or(0)
        };
        let matrices = outcome.matrices("matrices")?;
        matrices.iter().for_each(|(group, entries)| {
            let (shards, planned) = (entries.len(), seconds(group));
            let pools = format!("box ×{shards}");
            let row = format!("| {group} | {shards} | {pools} | {planned} |");
            assert!(outcome.summary.contains(&row), "{row}");
        });
        let total: u64 = matrices.keys().map(seconds).sum();
        assert_eq!(outcome.output("seconds")?, total.to_string());
        Ok::<(), Failure>(())
    });
}

#[test]
fn the_same_inputs_give_the_same_plan_but_for_its_timings() {
    check!().with_type::<Workspace>().for_each(|workspace| {
        if !REPLANS.spend_case() {
            return Ok(());
        }
        let case = Case::open(workspace)?;
        let first = case.plan(&Setup::run(1))?;
        let again = case.plan(&Setup::run(1))?;
        assert_eq!(first.without_timings(), again.without_timings());
        assert_eq!(first.outputs, again.outputs);
        assert_eq!(first.summary, again.summary);
        Ok::<(), Failure>(())
    });
}

#[test]
fn plan_json_names_the_versions_the_run_and_the_inputs() {
    check!().with_type::<Workspace>().for_each(|workspace| {
        if !FILES.spend_case() {
            return Ok(());
        }
        let case = Case::open(workspace)?;
        let setup = Setup::run(7)
            .input("vars", "spot=on")
            .input("max", "9")
            .input("explain", "nothing#here");
        let outcome = case.plan(&setup)?;
        let file = &outcome.file;
        let text = |path: &[&str]| Json::text(file, path);
        assert_eq!(text(&["turbo", "version"]), Some("2.11.13"));
        assert_eq!(text(&["turbo", "hasher"]), Some("shared-walk"));
        assert_eq!(text(&["run", "sha"]), Some("d4f8ba57"));
        assert_eq!(text(&["inputs", "vars", "spot"]), Some("on"));
        assert_eq!(Json::at(file, &["run", "id"]), Some(&Value::from(7)));
        assert_eq!(Json::at(file, &["inputs", "max"]), Some(&Value::from(9)));
        let hashed = Json::at(file, &["timings_ms", "hash"]);
        assert!(hashed.and_then(Value::as_u64).is_some_and(|ms| ms > 0));
        assert!(outcome.log.contains("explain nothing#here"));
        Ok::<(), Failure>(())
    });
}

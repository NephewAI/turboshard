//! The outputs and plan.json of a plan.

use crate::tests::support::Cases;
use std::collections::BTreeMap;

use bolero::check;
use serde_json::Value;
use turboshard_plan::JobGroup;

use super::support::{Budget, Case, Failure, Json, Setup, Workspace};

/// How many workspaces each property runs.
static MATRICES: Budget = Budget::of(Cases::FEW);
static COUNTS: Budget = Budget::of(Cases::FEW);
static REPLANS: Budget = Budget::of(Cases::FEW);
static FILES: Budget = Budget::of(Cases::FEW);

#[test]
fn the_matrices_hold_exactly_the_planned_tasks() {
    check!().with_type::<Workspace>().for_each(|workspace| {
        if !MATRICES.spend() {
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
        if !COUNTS.spend() {
            return Ok(());
        }
        let case = Case::open(workspace)?;
        let outcome = case.plan(&Setup::run(1))?;
        let counts: BTreeMap<JobGroup, usize> =
            serde_json::from_str(outcome.output("counts")?)?;
        let matrices = outcome.matrices("matrices")?;
        for (group, shards) in &counts {
            assert_eq!(matrices.get(group).map(Vec::len), Some(*shards));
        }
        let scripted = workspace.scripted(case.id);
        let empty = if scripted.is_empty() { "true" } else { "false" };
        assert_eq!(outcome.output("empty")?, empty);
        assert_eq!(outcome.output("tasks")?, scripted.len().to_string());
        Ok::<(), Failure>(())
    });
}

#[test]
fn the_same_inputs_give_the_same_plan_but_for_its_timings() {
    check!().with_type::<Workspace>().for_each(|workspace| {
        if !REPLANS.spend() {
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
        if !FILES.spend() {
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
        assert!(Json::at(file, &["timings_ms", "hash"]).is_some());
        assert!(outcome.log.contains("explain nothing#here"));
        Ok::<(), Failure>(())
    });
}

//! Plans after earlier runs: the cache's hits and its recorded durations.

use bolero::check;
use serde_json::Value;

use super::support::{CaseBudget, Failure, PlanCase, PlanSetup, PlanWorkspace};

/// How many workspaces each property runs.
static HITS: CaseBudget = CaseBudget::with_few_cases();
static WEIGHTS: CaseBudget = CaseBudget::with_few_cases();

#[test]
fn after_running_every_task_a_plan_plans_nothing_unless_forced_and_verified() {
    check!().with_type::<PlanWorkspace>().for_each(|workspace| {
        if !HITS.spend_case() {
            return Ok(());
        }
        let case = PlanCase::open_case(workspace)?;
        let first = case.plan_with(&PlanSetup::for_run(1))?;
        case.run_shards(&first.read_entries()?)?;
        let second = case.plan_with(&PlanSetup::for_run(2))?;
        assert!(
            second.planned_task_ids().is_empty(),
            "{:?}",
            second.planned_task_ids()
        );
        assert_eq!(second.output_text("empty")?, "true");
        let hits = second.file.pointer("/skipped/cache_hits");
        let scripted = workspace.scripted_tasks(case.id);
        assert_eq!(hits, Some(&Value::from(scripted.len())));
        let setup = PlanSetup::for_run(3)
            .with_input("force", "true")
            .with_input("verify", "true");
        let verified = case.plan_with(&setup)?;
        assert_eq!(verified.planned_task_ids(), scripted);
        let line = "verify: turbo's stock walk agrees";
        assert!(verified.log.contains(line), "{}", verified.log);
        assert!(!second.log.contains(line), "{}", second.log);
        Ok::<(), Failure>(())
    });
}

#[test]
fn a_task_weighs_what_the_cache_recorded_for_its_hash_in_a_recent_plan() {
    check!().with_type::<PlanWorkspace>().for_each(|workspace| {
        if !WEIGHTS.spend_case() {
            return Ok(());
        }
        let case = PlanCase::open_case(&workspace.with_passing_tasks())?;
        let first = case.plan_with(&PlanSetup::for_run(3001))?;
        case.run_shards(&first.read_entries()?)?;
        case.serve_recent(&[3001]);
        case.write("packages/p0/src/index.txt", "edited\n")?;
        let second = case.plan_with(&PlanSetup::for_run(3002))?;
        assert!(second.weighed_from(&first, 3001), "{}", second.file);
        Ok::<(), Failure>(())
    });
}

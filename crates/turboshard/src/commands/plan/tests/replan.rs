//! Plans after earlier runs: the cache's hits and its recorded durations.

use bolero::check;
use serde_json::Value;

use super::support::{Case, CaseBudget, Failure, Setup, Workspace};

/// How many workspaces each property runs.
static HITS: CaseBudget = CaseBudget::with_few_cases();
static WEIGHTS: CaseBudget = CaseBudget::with_few_cases();

#[test]
fn after_running_every_task_a_plan_plans_nothing_unless_forced_and_verified() {
    check!().with_type::<Workspace>().for_each(|workspace| {
        if !HITS.spend_case() {
            return Ok(());
        }
        let case = Case::open(workspace)?;
        let first = case.plan(&Setup::run(1))?;
        case.run_shards(&first.entries()?)?;
        let second = case.plan(&Setup::run(2))?;
        assert!(second.planned().is_empty(), "{:?}", second.planned());
        assert_eq!(second.output("empty")?, "true");
        let hits = second.file.pointer("/skipped/cache_hits");
        let scripted = workspace.scripted(case.id);
        assert_eq!(hits, Some(&Value::from(scripted.len())));
        let setup =
            Setup::run(3).input("force", "true").input("verify", "true");
        let verified = case.plan(&setup)?;
        assert_eq!(verified.planned(), scripted);
        let line = "verify: turbo's stock walk agrees";
        assert!(verified.log.contains(line), "{}", verified.log);
        assert!(!second.log.contains(line), "{}", second.log);
        Ok::<(), Failure>(())
    });
}

#[test]
fn a_task_weighs_what_the_cache_recorded_for_its_hash_in_a_recent_plan() {
    check!().with_type::<Workspace>().for_each(|workspace| {
        if !WEIGHTS.spend_case() {
            return Ok(());
        }
        let case = Case::open(&workspace.passing())?;
        let first = case.plan(&Setup::run(3001))?;
        case.run_shards(&first.entries()?)?;
        case.serve_recent(&[3001]);
        case.write("packages/p0/src/index.txt", "edited\n")?;
        let second = case.plan(&Setup::run(3002))?;
        assert!(second.weighed_from(&first, 3001), "{}", second.file);
        Ok::<(), Failure>(())
    });
}

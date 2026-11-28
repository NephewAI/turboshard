//! Plans after earlier runs: the cache's hits and its recorded durations.

use crate::tests::support::Cases;
use bolero::check;
use serde_json::Value;

use super::support::{Budget, Case, Failure, Json, Setup, Workspace};

/// How many workspaces each property runs.
static HITS: Budget = Budget::of(Cases::FEW);
static WEIGHTS: Budget = Budget::of(Cases::FEW);

#[test]
fn after_running_every_task_a_second_plan_plans_nothing() {
    check!().with_type::<Workspace>().for_each(|workspace| {
        if !HITS.spend() {
            return Ok(());
        }
        let case = Case::open(workspace)?;
        let first = case.plan(&Setup::run(1))?;
        case.run_shards(&first.entries()?)?;
        let second = case.plan(&Setup::run(2))?;
        assert!(second.planned().is_empty(), "{:?}", second.planned());
        assert_eq!(second.output("empty")?, "true");
        let hits = Json::at(&second.file, &["skipped", "cache_hits"]);
        let scripted = workspace.scripted(case.id).len();
        assert_eq!(hits, Some(&Value::from(scripted)));
        Ok::<(), Failure>(())
    });
}

#[test]
fn a_task_weighs_what_the_cache_recorded_for_its_hash_in_a_recent_plan() {
    check!().with_type::<Workspace>().for_each(|workspace| {
        if !WEIGHTS.spend() {
            return Ok(());
        }
        let case = Case::open(&workspace.passing())?;
        let first = case.plan(&Setup::run(3001))?;
        case.run_shards(&first.entries()?)?;
        case.serve_recent(&[3001]);
        case.write("packages/p0/src/index.txt", "edited\n")?;
        let second = case.plan(&Setup::run(3002).with_github())?;
        assert!(second.weighed_from(&first, 3001), "{}", second.file);
        Ok::<(), Failure>(())
    });
}

//! The cache that a plan stores its plan in, and what the routed shards say
//! about it.

use turboshard_plan::{PlanStep, PlanStore, RoutedShard};
use turboshard_turbo::RunKey;

use super::helpers::plan_workspaces::{
    PlanCase, PlanSetup, SINGLE, StepCaches,
};
use crate::lib_tests::helpers::mock_github::MockGithub;

/// Reads the store that every routed shard of the outcome names.
fn read_stores(
    matrices: impl IntoIterator<Item = RoutedShard>,
) -> Vec<PlanStore> {
    matrices.into_iter().map(|shard| shard.plan.store).collect()
}

#[test]
fn a_plan_with_a_turbo_remote_cache_stores_there_and_routes_to_it() {
    let outcome = PlanCase::open(&SINGLE).plan(&PlanSetup::for_run(1));
    let routed = outcome.matrices("matrices").into_values().flatten();
    let stores = read_stores(routed);
    assert!(!stores.is_empty());
    assert!(stores.iter().all(|store| *store == PlanStore::Turbo));
    assert_ne!(outcome.file, serde_json::Value::Null);
}

#[test]
fn a_plan_without_a_remote_cache_stores_in_the_actions_cache_and_routes_to_it()
{
    let case = PlanCase::open(&SINGLE);
    let mocks = MockGithub(case.id).serve_actions_cache_store("\"shards\"");
    let setup = PlanSetup::for_run(1).with_caches(StepCaches::Actions);
    let outcome = case.plan(&setup);
    let routed = outcome.matrices("matrices").into_values().flatten();
    let stores = read_stores(routed);
    assert!(!stores.is_empty());
    assert!(stores.iter().all(|store| *store == PlanStore::Actions));
    assert_eq!(mocks.reserve.calls(), 1);
    assert_eq!(mocks.upload.calls(), 1);
    assert_eq!(mocks.commit.calls(), 1);
}

#[test]
fn two_plan_jobs_of_one_run_store_in_entries_of_their_own() {
    let case = PlanCase::open(&SINGLE);
    let mock = MockGithub(case.id);
    let jobs = ["plan", "contract"];
    let reserves = jobs.map(|job| {
        let step = PlanStep {
            job: job.to_owned(),
            action: "__run".to_owned(),
        };
        let key = RunKey {
            step,
            ..case.stored_key(1)
        };
        let name = format!("turboshard-plan-{}", key.derive_plan_hash());
        mock.serve_actions_cache_store_named(&name, "\"shards\"")
            .reserve
    });
    for job in jobs {
        let setup = PlanSetup::for_run(1)
            .with_caches(StepCaches::Actions)
            .with_variable("GITHUB_JOB", job);
        case.plan(&setup);
    }
    for reserve in reserves {
        assert_eq!(reserve.calls(), 1);
    }
}

#[test]
fn a_plan_that_cannot_store_its_plan_in_the_actions_cache_fails() {
    let case = PlanCase::open(&SINGLE);
    let mocks = MockGithub(case.id).serve_actions_cache_store("never sent");
    let setup = PlanSetup::for_run(1).with_caches(StepCaches::Actions);
    let failure = case.attempt_plan(&setup).unwrap_err();
    let said = format!("{:#}", failure.report);
    assert!(
        said.contains("couldn't store the plan in the GitHub Actions cache"),
        "{said}"
    );
    assert_eq!(mocks.commit.calls(), 0);
}

#[test]
fn a_plan_with_no_remote_cache_and_no_actions_cache_fails_not_stores_locally() {
    let case = PlanCase::open(&SINGLE);
    let setup = PlanSetup::for_run(1).with_caches(StepCaches::Neither);
    let failure = case.attempt_plan(&setup).unwrap_err();
    let said = format!("{:#}", failure.report);
    assert!(said.contains("no cache can hold the plan"), "{said}");
}

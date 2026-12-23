//! This module checks that a setup that reads another setup's output or comes
//! after it starts after it, that a failed setup fails only the readiness that
//! includes it, that a cancelled shard stops its setups and that the setups a
//! pool provides are never resolved.

use std::collections::BTreeSet;

use futures::future::join_all;
use rstest::rstest;
use turboshard_plan::CapName;

use super::helpers::{TestRepo, pick_caps, pick_env_of};
use crate::{
    ConditionStatus, RunningSetups, SetupPlan, SetupRecipe, SetupVerdict,
};

const READS: &str = concat!(
    "- shell: bash\n",
    "  run: echo \"got=${{ steps.gen.outputs.v }}\" >> \"$GITHUB_ENV\"\n"
);
const FOLLOWS: &str =
    "- shell: bash\n  run: echo \"got=ready\" >> \"$GITHUB_ENV\"\n";

#[rstest]
#[case::reads_the_output(READS, &[])]
#[case::only_comes_after(FOLLOWS, &["first"])]
#[tokio::test(flavor = "multi_thread")]
async fn a_setup_that_reads_an_output_or_is_after_another_starts_after_it(
    #[case] second_steps: &str,
    #[case] after: &[&str],
) {
    let repo = TestRepo::new().unwrap();
    let first = SetupRecipe::from_steps_yaml(
        "first",
        concat!(
            "- id: gen\n  shell: bash\n  run: |\n    sleep 0.3\n",
            "    echo \"v=ready\" >> \"$GITHUB_OUTPUT\"\n"
        ),
    );
    let second = SetupRecipe::from_steps_yaml("second", second_steps)
        .with_waits_after(after);
    let running = repo.start_setups(vec![first, second], &["second"]);
    let exports = running.wait_for(&pick_caps(&["second"])).await.unwrap();
    running.finish_posts(ConditionStatus::Success).await;
    let timings = running.setup_timings().await;
    let at = |name: &str| timings.iter().find(|t| t.capability.0 == name);
    let (first, second) = (at("first").unwrap(), at("second").unwrap());
    assert!(second.started >= first.ended);
    assert_eq!(pick_env_of(&exports, "got").as_deref(), Some("ready"));
    let outputs = running.step_outputs().await;
    let named: Vec<(&str, &str)> = outputs
        .iter()
        .map(|o| (o.name.as_str(), o.value.as_str()))
        .collect();
    assert_eq!(named, [("gen-v", "ready")]);
}

const NAMES: [&str; 4] = ["a", "b", "c", "d"];

/// Waits for the setups that the bits of `needed` pick, which fails when one of
/// them ended failed.
async fn check_selection(
    running: &RunningSetups,
    failing: &[&str],
    needed: u8,
) {
    let wanted: Vec<&str> = (0..NAMES.len())
        .filter(|n| needed & (1_u8 << n) != 0)
        .filter_map(|n| NAMES.get(n).copied())
        .collect();
    let ends_failed = |name: &str| {
        failing.contains(&name) || (name == "d" && failing.contains(&"a"))
    };
    let result = running.wait_for(&pick_caps(&wanted)).await;
    assert_eq!(result.is_err(), wanted.iter().any(|n| ends_failed(n)));
    if let Err(failed) = result {
        let name = failed.capability.0.as_str();
        assert!(wanted.contains(&name) && ends_failed(name));
        assert_eq!(failed.reason.contains("`a` failed first"), name == "d");
    }
}

#[rstest]
#[case::none_fail(&[])]
#[case::a_fails(&["a"])]
#[case::b_fails(&["b"])]
#[case::c_fails(&["c"])]
#[case::a_and_b_fail(&["a", "b"])]
#[case::a_and_c_fail(&["a", "c"])]
#[case::b_and_c_fail(&["b", "c"])]
#[case::all_fail(&["a", "b", "c"])]
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_setup_fails_only_the_readiness_that_includes_it(
    #[case] failing: &[&str],
) {
    let repo = TestRepo::new().unwrap();
    let setups = NAMES.map(|name| {
        let run = if failing.contains(&name) {
            "exit 1"
        } else {
            "true"
        };
        let steps = format!("- shell: bash\n  run: {run}\n");
        let setup = SetupRecipe::from_steps_yaml(name, &steps);
        if name == "d" {
            setup.with_waits_after(&["a"])
        } else {
            setup
        }
    });
    let running = repo.start_setups(setups.into(), &NAMES);
    let checks = (1_u8..16).map(|n| check_selection(&running, failing, n));
    join_all(checks).await;
    // "d" never starts after a failed "a", so it has no timing
    for timing in running.setup_timings().await {
        let failed = failing.contains(&timing.capability.0.as_str());
        assert_eq!(timing.verdict == SetupVerdict::Failed, failed);
    }
}

#[rstest]
#[case::the_slow_one("slow")]
#[case::the_next_one("next")]
#[case::the_last_one("last")]
#[tokio::test(flavor = "multi_thread")]
async fn a_cancelled_shard_leaves_the_setups_waited_for_unfinished(
    #[case] waited_for: &str,
) {
    let repo = TestRepo::new().unwrap();
    let slow = "- shell: bash\n  run: sleep 1\n";
    let quick = "- shell: bash\n  run: true\n";
    let setups = vec![
        SetupRecipe::from_steps_yaml("slow", slow),
        SetupRecipe::from_steps_yaml("next", quick).with_waits_after(&["slow"]),
        SetupRecipe::from_steps_yaml("last", quick).with_waits_after(&["next"]),
    ];
    let running = repo.start_setups(setups, &[waited_for]);
    let outcomes = running.finish_posts(ConditionStatus::Cancelled).await;
    assert!(outcomes.is_empty());
    let failed = running
        .wait_for(&pick_caps(&[waited_for]))
        .await
        .unwrap_err();
    assert_eq!(failed.capability.to_string(), waited_for);
    assert!(failed.reason.contains("stopped without finishing"));
}

#[rstest]
#[case::nothing_provided(&[], &["app", "db"])]
#[case::db_provided(&["db"], &["app"])]
#[case::both_provided(&["app", "db"], &[])]
fn a_provided_setup_is_left_out_even_when_a_needed_setup_waits_for_it(
    #[case] provided: &[&str],
    #[case] resolved: &[&str],
) {
    let db = SetupRecipe::from_steps_yaml("db", "- run: \"true\"\n");
    let app = SetupRecipe::from_steps_yaml("app", "- run: \"true\"\n")
        .with_waits_after(&["db"]);
    let plan = SetupPlan::check_setups(vec![db, app]).unwrap();
    let needs = BTreeSet::from([CapName::from("app")]);
    let got = plan.resolve_needed_setups(&needs, &pick_caps(provided));
    assert_eq!(got, pick_caps(resolved));
}
